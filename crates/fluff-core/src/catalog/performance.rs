use super::*;
use crate::model::Category::Performance as P;

pub(super) fn tweaks() -> Vec<Tweak> {
    let fs = r"SYSTEM\CurrentControlSet\Control\FileSystem";
    vec![
        tw(P, "menu_show_delay", Risk::Safe)
            .rec()
            .sz(CU, r"Control Panel\Desktop", "MenuShowDelay", "0", Some("400"))
            .explorer()
            .done(),
        tw(P, "startup_delay", Risk::Safe)
            .rec()
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
                "StartupDelayInMSec",
                0,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
                "WaitForIdleState",
                0,
                None,
            )
            .done(),
        tw(P, "priority_separation", Risk::Safe)
            .rec()
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Control\PriorityControl",
                "Win32PrioritySeparation",
                0x26,
                Some(2),
            )
            .done(),
        tw(P, "reduce_animations", Risk::Safe)
            .sz(CU, r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0", Some("1"))
            .dw(CU, ADVANCED, "TaskbarAnimations", 0, None)
            .dw(CU, r"Software\Microsoft\Windows\DWM", "EnableAeroPeek", 0, Some(1))
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
                "VisualFXSetting",
                3,
                None,
            )
            .explorer()
            .done(),
        tw(P, "fast_startup_off", Risk::Safe)
            .rec()
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Power",
                "HiberbootEnabled",
                0,
                Some(1),
            )
            .done(),
        tw(P, "hibernation_off", Risk::Moderate)
            .shell(
                vec![Cmd::new("powercfg.exe", &["/hibernate", "off"])],
                vec![Cmd::new("powercfg.exe", &["/hibernate", "on"])],
                Probe::RegEquals {
                    hive: LM,
                    key: r"SYSTEM\CurrentControlSet\Control\Power".into(),
                    name: "HibernateEnabled".into(),
                    value: RegValue::Dword(0),
                },
            )
            .done(),
        tw(P, "paging_executive", Risk::Moderate)
            .dw(LM, MEMORY_MANAGEMENT, "DisablePagingExecutive", 1, Some(0))
            .reboot()
            .done(),
        tw(P, "ntfs_last_access", Risk::Safe)
            .rec()
            .dw(LM, fs, "NtfsDisableLastAccessUpdate", 0x8000_0001, Some(0x8000_0002))
            .reboot()
            .done(),
        tw(P, "ntfs_8dot3", Risk::Safe)
            .rec()
            .dw(LM, fs, "NtfsDisable8dot3NameCreation", 1, Some(2))
            .reboot()
            .done(),
        tw(P, "memory_compression_off", Risk::Moderate)
            .shell(
                vec![Cmd::powershell("Disable-MMAgent -MemoryCompression")],
                vec![Cmd::powershell("Enable-MMAgent -MemoryCompression")],
                Probe::OutputEquals {
                    cmd: Cmd::powershell("(Get-MMAgent).MemoryCompression"),
                    expect: "False".into(),
                },
            )
            .reboot()
            .done(),
        tw(P, "sysmain_off", Risk::Moderate)
            .svc("SysMain", StartType::Disabled, StartType::Automatic)
            .done(),
        tw(P, "search_indexing_off", Risk::Moderate)
            .svc("WSearch", StartType::Disabled, StartType::Automatic)
            .done(),
        tw(P, "background_apps_off", Risk::Moderate)
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
                "LetAppsRunInBackground",
                2,
                None,
            )
            .done(),
        tw(P, "fast_shutdown", Risk::Safe)
            .rec()
            .sz(
                LM,
                r"SYSTEM\CurrentControlSet\Control",
                "WaitToKillServiceTimeout",
                "2000",
                Some("5000"),
            )
            .done(),
        tw(P, "auto_end_tasks", Risk::Moderate)
            .sz(CU, r"Control Panel\Desktop", "AutoEndTasks", "1", None)
            .sz(CU, r"Control Panel\Desktop", "HungAppTimeout", "2000", None)
            .sz(CU, r"Control Panel\Desktop", "WaitToKillAppTimeout", "2000", None)
            .done(),
    ]
}
