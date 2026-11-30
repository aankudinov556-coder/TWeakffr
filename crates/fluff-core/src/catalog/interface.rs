use super::*;
use crate::model::Category::Interface as I;

pub(super) fn tweaks() -> Vec<Tweak> {
    let personalize = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    vec![
        tw(I, "classic_context_menu", Risk::Safe)
            .sz(
                CU,
                r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
                "",
                "",
                None,
            )
            .explorer()
            .done(),
        tw(I, "taskbar_left", Risk::Safe)
            .dw(CU, ADVANCED, "TaskbarAl", 0, None)
            .done(),
        tw(I, "file_extensions", Risk::Safe)
            .rec()
            .dw(CU, ADVANCED, "HideFileExt", 0, Some(1))
            .explorer()
            .done(),
        tw(I, "hidden_files", Risk::Safe)
            .dw(CU, ADVANCED, "Hidden", 1, Some(2))
            .explorer()
            .done(),
        tw(I, "widgets_off", Risk::Safe)
            .rec()
            .dw(LM, r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0, None)
            .explorer()
            .done(),
        tw(I, "chat_icon_off", Risk::Safe)
            .dw(CU, ADVANCED, "TaskbarMn", 0, None)
            .done(),
        tw(I, "task_view_off", Risk::Safe)
            .dw(CU, ADVANCED, "ShowTaskViewButton", 0, None)
            .done(),
        tw(I, "search_icon_only", Risk::Safe)
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Search",
                "SearchboxTaskbarMode",
                1,
                None,
            )
            .done(),
        tw(I, "start_recommendations_off", Risk::Safe)
            .rec()
            .min_build(WIN11_22H2)
            .dw(CU, ADVANCED, "Start_IrisRecommendations", 0, None)
            .dw(CU, ADVANCED, "Start_AccountNotifications", 0, None)
            .explorer()
            .done(),
        tw(I, "open_this_pc", Risk::Safe)
            .dw(CU, ADVANCED, "LaunchTo", 1, None)
            .done(),
        tw(I, "dark_mode", Risk::Safe)
            .dw(CU, personalize, "AppsUseLightTheme", 0, Some(1))
            .dw(CU, personalize, "SystemUsesLightTheme", 0, Some(1))
            .done(),
        tw(I, "transparency_off", Risk::Safe)
            .dw(CU, personalize, "EnableTransparency", 0, Some(1))
            .done(),
        tw(I, "end_task", Risk::Safe)
            .rec()
            .min_build(WIN11_23H2)
            .dw(
                CU,
                &format!(r"{ADVANCED}\TaskbarDeveloperSettings"),
                "TaskbarEndTask",
                1,
                None,
            )
            .done(),
        tw(I, "verbose_status", Risk::Safe)
            .dw(
                LM,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                "VerboseStatus",
                1,
                None,
            )
            .done(),
        tw(I, "lockscreen_tips_off", Risk::Safe)
            .rec()
            .dw(CU, CDM, "RotatingLockScreenOverlayEnabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-338387Enabled", 0, Some(1))
            .done(),
        tw(I, "clock_seconds", Risk::Safe)
            .min_build(WIN11_22H2)
            .dw(CU, ADVANCED, "ShowSecondsInSystemClock", 1, None)
            .explorer()
            .done(),
        tw(I, "compact_explorer", Risk::Safe)
            .dw(CU, ADVANCED, "UseCompactMode", 1, None)
            .explorer()
            .done(),
        tw(I, "no_shortcut_suffix", Risk::Safe)
            .sz(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\NamingTemplates",
                "ShortcutNameTemplate",
                "%s.lnk",
                None,
            )
            .done(),
    ]
}
