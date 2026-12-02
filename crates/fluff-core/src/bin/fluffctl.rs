//! `fluffctl` — command-line interface to the FluffOS Tuner engine.
//!
//! ```text
//! fluffctl [--demo] [--lang ru|en] <command> [args]
//!
//!   list [category]            list tweaks with their status
//!   status <id>                show one tweak in detail
//!   apply <id>... [--yes-dangerous]
//!   revert <id>...             restore the pre-tweak state
//!   reset <id>...              write stock Windows defaults
//!   profile <name> [--dry-run] apply a preset
//!   profiles                   list presets
//!   export <file>              save applied tweak ids
//!   import <file> [--dry-run]  apply tweak ids from a file
//!   clean [--scan]             disk cleanup (default targets)
//!   info                       system information
//! ```

use fluff_core::backup::BackupStore;
use fluff_core::cleaner;
use fluff_core::i18n::{Lang, tr};
use fluff_core::profiles::{ProfileId, profile_tweaks};
use fluff_core::settings::{AppPaths, ExportedConfig};
use fluff_core::{Category, Engine, Risk, Tweak, TweakStatus, catalog, platform_system};
use std::process::ExitCode;

struct Ctx {
    engine: Engine,
    lang: Lang,
    paths: AppPaths,
}

fn status_text(lang: Lang, s: &TweakStatus) -> String {
    match s {
        TweakStatus::Applied => tr(lang, "status.applied").to_owned(),
        TweakStatus::NotApplied => tr(lang, "status.not_applied").to_owned(),
        TweakStatus::Partial => tr(lang, "status.partial").to_owned(),
        TweakStatus::Unsupported => tr(lang, "status.unsupported").to_owned(),
        TweakStatus::Unknown(e) => format!("{} ({e})", tr(lang, "status.unknown")),
    }
}

fn find(id: &str) -> Result<&'static Tweak, String> {
    catalog()
        .get(id)
        .ok_or_else(|| format!("unknown tweak `{id}` (see `fluffctl list`)"))
}

fn apply_ids(ctx: &mut Ctx, ids: &[String], allow_dangerous: bool, dry_run: bool) -> Result<(), String> {
    let mut failed = 0;
    let mut applied = 0;
    for id in ids {
        let t = find(id)?;
        if t.risk == Risk::Dangerous && !allow_dangerous {
            eprintln!("✗ {id}: dangerous tweak, pass --yes-dangerous to apply it");
            failed += 1;
            continue;
        }
        let st = ctx.engine.status(t);
        if st.is_applied() || st == TweakStatus::Unsupported {
            println!("· {id}: {}", status_text(ctx.lang, &st));
            continue;
        }
        if dry_run {
            println!("→ {id}: {}", tr(ctx.lang, &t.name_key()));
            continue;
        }
        match ctx.engine.apply(t) {
            Ok(_) => {
                applied += 1;
                println!("✓ {id}: {}", tr(ctx.lang, &t.name_key()));
            }
            Err(e) => {
                failed += 1;
                eprintln!("✗ {id}: {e}");
            }
        }
    }
    if !dry_run {
        println!("{applied} applied, {failed} failed");
    }
    if failed > 0 {
        Err(format!("{failed} tweak(s) failed"))
    } else {
        Ok(())
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut demo = false;
    let mut lang = Lang::En;
    let mut rest = Vec::new();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--demo" => demo = true,
            "--lang" => {
                lang = match it.next().as_deref() {
                    Some("ru") => Lang::Ru,
                    Some("en") => Lang::En,
                    other => return Err(format!("unknown language {other:?}")),
                }
            }
            "-h" | "--help" => {
                println!("{}", include_str!("fluffctl_help.txt"));
                return Ok(());
            }
            _ => rest.push(a),
        }
    }
    let paths = AppPaths::detect();
    let paths = if demo { paths.demo() } else { paths };
    let backups = BackupStore::load(paths.backups()).map_err(|e| e.to_string())?;
    let engine = Engine::new(platform_system(demo), backups);
    let mut ctx = Ctx { engine, lang, paths };
    let flag = |name: &str| rest.iter().any(|a| a == name);
    let positional: Vec<String> = rest.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    let Some(cmd) = positional.first().cloned() else {
        println!("{}", include_str!("fluffctl_help.txt"));
        return Ok(());
    };
    let params = &positional[1..];
    match cmd.as_str() {
        "list" => {
            let cat = match params.first() {
                Some(k) => Some(Category::from_key(k).ok_or_else(|| format!("unknown category {k}"))?),
                None => None,
            };
            for t in catalog().tweaks.iter().filter(|t| cat.is_none_or(|c| c == t.category)) {
                let st = ctx.engine.status(t);
                let mark = match st {
                    TweakStatus::Applied => "●",
                    TweakStatus::Partial => "◐",
                    TweakStatus::Unsupported => "–",
                    _ => "○",
                };
                println!(
                    "{mark} {:<44} {:<10} {}",
                    t.id,
                    tr(lang, &format!("risk.{}", t.risk.key())),
                    tr(lang, &t.name_key())
                );
            }
            Ok(())
        }
        "status" => {
            let t = find(params.first().ok_or("usage: status <id>")?)?;
            println!("{}", tr(lang, &t.name_key()));
            println!("  {}", tr(lang, &t.desc_key()));
            println!("  status: {}", status_text(lang, &ctx.engine.status(t)));
            println!("  risk:   {}", tr(lang, &format!("risk.{}", t.risk.key())));
            println!(
                "  restart: {:?}, admin: {}, reversible: {}",
                t.restart,
                t.needs_admin(),
                t.reversible()
            );
            println!("  backup: {}", ctx.engine.has_backup(&t.id));
            for a in &t.actions {
                println!("  - {}", a.describe());
            }
            Ok(())
        }
        "apply" => apply_ids(&mut ctx, params, flag("--yes-dangerous"), flag("--dry-run")),
        "revert" | "reset" => {
            let mut failed = 0;
            for id in params {
                let t = find(id)?;
                let res = if cmd == "revert" {
                    ctx.engine.revert(t)
                } else {
                    ctx.engine.reset_default(t)
                };
                match res {
                    Ok(o) => {
                        println!("✓ {id}");
                        for w in o.warnings {
                            println!("  ! {w}");
                        }
                    }
                    Err(e) => {
                        failed += 1;
                        eprintln!("✗ {id}: {e}");
                    }
                }
            }
            if failed > 0 {
                Err(format!("{failed} tweak(s) failed"))
            } else {
                Ok(())
            }
        }
        "profiles" => {
            for p in ProfileId::ALL {
                let ids = profile_tweaks(catalog(), p);
                println!(
                    "{:<12} {:>3} tweaks  {}",
                    p.key(),
                    ids.len(),
                    tr(lang, &format!("profile.{}.desc", p.key()))
                );
            }
            Ok(())
        }
        "profile" => {
            let name = params.first().ok_or("usage: profile <name>")?;
            let p = ProfileId::from_key(name).ok_or_else(|| format!("unknown profile {name}"))?;
            let ids = profile_tweaks(catalog(), p);
            apply_ids(&mut ctx, &ids, false, flag("--dry-run"))
        }
        "export" => {
            let file = params.first().ok_or("usage: export <file>")?;
            let ids: Vec<String> = catalog()
                .tweaks
                .iter()
                .filter(|t| ctx.engine.status(t).is_applied())
                .map(|t| t.id.clone())
                .collect();
            std::fs::write(file, ExportedConfig::new(ids.clone()).to_json()).map_err(|e| e.to_string())?;
            println!("exported {} tweaks to {file}", ids.len());
            Ok(())
        }
        "import" => {
            let file = params.first().ok_or("usage: import <file>")?;
            let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let cfg = ExportedConfig::from_json(&text, |id| catalog().get(id).is_some())?;
            apply_ids(&mut ctx, &cfg.tweaks, false, flag("--dry-run"))
        }
        "clean" => {
            let scan_only = flag("--scan");
            let mut total = 0u64;
            for t in cleaner::TARGETS.iter().filter(|t| t.default_on) {
                let roots = cleaner::resolve_roots(t, |s| ctx.engine.sys.expand_env(s));
                if scan_only || fluff_core::is_simulated(demo) {
                    let r = cleaner::scan(&roots, t.pattern);
                    total += r.bytes;
                    println!(
                        "{:<44} {:>10}",
                        tr(lang, &format!("clean.{}.name", t.id)),
                        cleaner::format_bytes(r.bytes)
                    );
                } else {
                    let r = cleaner::clean(&roots, t.pattern);
                    total += r.freed;
                    println!(
                        "{:<44} {:>10}",
                        tr(lang, &format!("clean.{}.name", t.id)),
                        cleaner::format_bytes(r.freed)
                    );
                }
            }
            println!("total: {}", cleaner::format_bytes(total));
            Ok(())
        }
        "docs" => {
            println!("# {}\n", tr(lang, "app.name"));
            for cat in Category::ALL {
                println!("## {}\n", tr(lang, &format!("cat.{}.name", cat.key())));
                println!("{}\n", tr(lang, &format!("cat.{}.desc", cat.key())));
                println!(
                    "| ID | {} | Risk | Restart | Changes |",
                    if lang == Lang::Ru { "Твик" } else { "Tweak" }
                );
                println!("|---|---|---|---|---|");
                for t in catalog().by_category(cat) {
                    let changes: Vec<String> = t
                        .actions
                        .iter()
                        .map(|a| format!("`{}`", a.describe().replace('|', "\\|")))
                        .collect();
                    println!(
                        "| `{}` | **{}**<br>{} | {} | {:?} | {} |",
                        t.id,
                        tr(lang, &t.name_key()),
                        tr(lang, &t.desc_key()),
                        tr(lang, &format!("risk.{}", t.risk.key())),
                        t.restart,
                        changes.join("<br>")
                    );
                }
                println!();
            }
            Ok(())
        }
        "info" => {
            let os = ctx.engine.sys.os_info();
            println!("OS:     {}", os.pretty());
            println!("GPU:    {}", ctx.engine.sys.gpu_names().join(", "));
            println!("Admin:  {}", ctx.engine.sys.is_admin());
            println!("Data:   {}", ctx.paths.dir.display());
            println!("Demo:   {}", fluff_core::is_simulated(demo));
            println!("Tweaks: {}", catalog().len());
            Ok(())
        }
        other => Err(format!("unknown command `{other}` (try --help)")),
    }
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
