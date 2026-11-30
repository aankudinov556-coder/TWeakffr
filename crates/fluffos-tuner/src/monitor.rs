//! Live system monitoring on a background thread (sysinfo), or a
//! deterministic fake feed for tests and screenshots.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const HISTORY: usize = 60;
pub const INTERVAL: Duration = Duration::from_millis(1000);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// 0..100
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    /// bytes per second
    pub rx: f64,
    pub tx: f64,
    /// 0..100 when the platform reports it
    pub gpu: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub history: VecDeque<Sample>,
    pub cpu_name: String,
    pub threads: usize,
    pub disk_used: u64,
    pub disk_total: u64,
    pub uptime: u64,
    /// Fraction (0..1) of the current interval elapsed — for smooth scrolling.
    pub scroll: f32,
}

impl Snapshot {
    pub fn last(&self) -> Sample {
        self.history.back().copied().unwrap_or_default()
    }

    pub fn series(&self, f: impl Fn(&Sample) -> f32) -> Vec<f32> {
        self.history.iter().map(f).collect()
    }
}

#[derive(Default)]
struct Shared {
    snap: Snapshot,
    last_sample: Option<Instant>,
}

#[derive(Clone)]
pub struct Monitor {
    shared: Arc<Mutex<Shared>>,
    fake: bool,
}

impl Monitor {
    /// Starts the sampling thread. `ctx` is repainted on every sample.
    pub fn spawn(ctx: egui::Context) -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let s2 = shared.clone();
        std::thread::Builder::new()
            .name("fluff-monitor".into())
            .spawn(move || sample_loop(s2, ctx))
            .ok();
        Self { shared, fake: false }
    }

    /// Deterministic synthetic data (tests, screenshots, demo previews).
    pub fn fake() -> Self {
        let mut snap = Snapshot {
            cpu_name: "AMD Ryzen 7 7800X3D 8-Core Processor".into(),
            threads: 16,
            disk_used: 612 * 1024 * 1024 * 1024,
            disk_total: 1863 * 1024 * 1024 * 1024,
            uptime: 3 * 3600 + 25 * 60,
            ..Default::default()
        };
        for i in 0..HISTORY {
            let t = i as f32 * 0.35;
            snap.history.push_back(Sample {
                cpu: 22.0 + 14.0 * (t * 0.9).sin() + 7.0 * (t * 2.3).cos(),
                ram_used: ((14.2 + 1.1 * (t * 0.4).sin()) * 1024.0 * 1024.0 * 1024.0) as u64,
                ram_total: 32 * 1024 * 1024 * 1024,
                rx: (900.0 + 700.0 * (t * 1.1).sin().abs()) as f64 * 1024.0,
                tx: (120.0 + 90.0 * (t * 0.7).cos().abs()) as f64 * 1024.0,
                gpu: Some(35.0 + 20.0 * (t * 0.6).sin()),
            });
        }
        Self {
            shared: Arc::new(Mutex::new(Shared {
                snap,
                last_sample: None,
            })),
            fake: true,
        }
    }

    pub fn is_fake(&self) -> bool {
        self.fake
    }

    pub fn snapshot(&self) -> Snapshot {
        let g = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = g.snap.clone();
        s.scroll = g
            .last_sample
            .map(|t| (t.elapsed().as_secs_f32() / INTERVAL.as_secs_f32()).min(1.0))
            .unwrap_or(0.0);
        s
    }
}

fn sample_loop(shared: Arc<Mutex<Shared>>, ctx: egui::Context) {
    use sysinfo::{Gpus, Networks, System};
    let Ok(mut sys) = System::new() else { return };
    sys.refresh_cpu_all();
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_owned())
        .unwrap_or_default();
    let threads = sys.cpus().len();
    let mut nets = Networks::new_with_refreshed_list().ok();
    let mut gpus = Gpus::new_with_refreshed_list().ok();
    {
        let mut g = shared.lock().unwrap_or_else(|e| e.into_inner());
        g.snap.cpu_name = cpu_name;
        g.snap.threads = threads;
    }
    let mut last = Instant::now();
    let mut tick = 0u64;
    loop {
        std::thread::sleep(INTERVAL);
        let dt = last.elapsed().as_secs_f64().max(0.001);
        last = Instant::now();
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let (rx, tx) = match nets.as_mut() {
            Some(n) => {
                n.refresh(true);
                n.iter()
                    .fold((0u64, 0u64), |(r, t), (_, d)| (r + d.received(), t + d.transmitted()))
            }
            None => (0, 0),
        };
        let gpu = gpus.as_mut().and_then(|g| {
            g.refresh(false);
            g.iter().filter_map(|x| x.usage()).reduce(f32::max)
        });
        let sample = Sample {
            cpu: sys.global_cpu_usage(),
            ram_used: sys.used_memory(),
            ram_total: sys.total_memory(),
            rx: rx as f64 / dt,
            tx: tx as f64 / dt,
            gpu,
        };
        let disk = if tick.is_multiple_of(10) { system_disk() } else { None };
        {
            let mut g = shared.lock().unwrap_or_else(|e| e.into_inner());
            g.snap.history.push_back(sample);
            while g.snap.history.len() > HISTORY {
                g.snap.history.pop_front();
            }
            if let Some((used, total)) = disk {
                g.snap.disk_used = used;
                g.snap.disk_total = total;
            }
            g.snap.uptime = System::uptime().unwrap_or(0);
            g.last_sample = Some(Instant::now());
        }
        tick += 1;
        ctx.request_repaint();
    }
}

fn system_disk() -> Option<(u64, u64)> {
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    let sys_root = if cfg!(windows) {
        std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\"
    } else {
        "/".into()
    };
    let d = disks
        .iter()
        .find(|d| d.mount_point().to_string_lossy().eq_ignore_ascii_case(&sys_root))
        .or_else(|| disks.iter().max_by_key(|d| d.total_space()))?;
    Some((d.total_space() - d.available_space(), d.total_space()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_monitor_is_deterministic_and_full() {
        let a = Monitor::fake().snapshot();
        let b = Monitor::fake().snapshot();
        assert_eq!(a.history.len(), HISTORY);
        assert_eq!(a.history, b.history);
        assert!(a.history.iter().all(|s| (0.0..=100.0).contains(&s.cpu)));
        assert_eq!(a.scroll, 0.0);
        assert!(a.disk_used < a.disk_total);
    }

    #[test]
    fn real_monitor_samples() {
        let m = Monitor::spawn(egui::Context::default());
        std::thread::sleep(Duration::from_millis(2300));
        let s = m.snapshot();
        assert!(!s.history.is_empty(), "no samples collected");
        assert!(s.last().ram_total > 0);
        assert!(s.threads > 0);
    }
}
