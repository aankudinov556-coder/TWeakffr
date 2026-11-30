use super::*;
use crate::model::Category::Gaming as G;

pub(super) fn tweaks() -> Vec<Tweak> {
    let games = format!(r"{SYSTEM_PROFILE}\Tasks\Games");
    let gcs = r"System\GameConfigStore";
    let acc = r"Control Panel\Accessibility";
    vec![
        tw(G, "game_mode", Risk::Safe)
            .rec()
            .dw(CU, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1, None)
            .dw(CU, r"Software\Microsoft\GameBar", "AllowAutoGameMode", 1, None)
            .done(),
        tw(G, "game_dvr_off", Risk::Safe)
            .rec()
            .dw(CU, gcs, "GameDVR_Enabled", 0, Some(1))
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
                None,
            )
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
                "AllowGameDVR",
                0,
                None,
            )
            .done(),
        tw(G, "gamebar_tips_off", Risk::Safe)
            .dw(CU, r"Software\Microsoft\GameBar", "ShowStartupPanel", 0, None)
            .dw(CU, r"Software\Microsoft\GameBar", "UseNexusForGameBarEnabled", 0, None)
            .done(),
        tw(G, "hags", Risk::Moderate)
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "HwSchMode",
                2,
                None,
            )
            .reboot()
            .done(),
        tw(G, "mmcss_games", Risk::Safe)
            .rec()
            .dw(LM, &games, "Priority", 6, Some(2))
            .sz(LM, &games, "Scheduling Category", "High", Some("Medium"))
            .sz(LM, &games, "SFIO Priority", "High", Some("Normal"))
            .dw(LM, SYSTEM_PROFILE, "SystemResponsiveness", 10, Some(20))
            .reboot()
            .done(),
        tw(G, "mouse_accel_off", Risk::Safe)
            .rec()
            .sz(CU, r"Control Panel\Mouse", "MouseSpeed", "0", Some("1"))
            .sz(CU, r"Control Panel\Mouse", "MouseThreshold1", "0", Some("6"))
            .sz(CU, r"Control Panel\Mouse", "MouseThreshold2", "0", Some("10"))
            .explorer()
            .done(),
        tw(G, "sticky_keys_off", Risk::Safe)
            .rec()
            .sz(CU, &format!(r"{acc}\StickyKeys"), "Flags", "506", Some("510"))
            .sz(CU, &format!(r"{acc}\Keyboard Response"), "Flags", "122", Some("126"))
            .sz(CU, &format!(r"{acc}\ToggleKeys"), "Flags", "58", Some("62"))
            .explorer()
            .done(),
        tw(G, "fse_off", Risk::Moderate)
            .dw(CU, gcs, "GameDVR_HonorUserFSEBehaviorMode", 1, Some(0))
            .dw(CU, gcs, "GameDVR_FSEBehavior", 2, None)
            .dw(CU, gcs, "GameDVR_DXGIHonorFSEWindowsCompatible", 1, Some(0))
            .done(),
        tw(G, "windowed_optimizations", Risk::Safe)
            .min_build(WIN11_22H2)
            .sz(
                CU,
                r"Software\Microsoft\DirectX\UserGpuPreferences",
                "DirectXUserGlobalSettings",
                "SwapEffectUpgradeEnable=1;",
                None,
            )
            .done(),
        tw(G, "dynamic_tick_off", Risk::Moderate)
            .shell(
                vec![Cmd::new("bcdedit.exe", &["/set", "disabledynamictick", "yes"])],
                vec![Cmd::new("bcdedit.exe", &["/deletevalue", "disabledynamictick"])],
                Probe::LineStartsWith {
                    cmd: Cmd::new("bcdedit.exe", &["/enum", "{current}"]),
                    prefix: "disabledynamictick".into(),
                },
            )
            .reboot()
            .done(),
        tw(G, "global_timer_resolution", Risk::Moderate)
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
                "GlobalTimerResolutionRequests",
                1,
                None,
            )
            .reboot()
            .done(),
    ]
}
