use super::*;
use crate::model::Category::Privacy as V;

pub(super) fn tweaks() -> Vec<Tweak> {
    let data_collection = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";
    let system_policy = r"SOFTWARE\Policies\Microsoft\Windows\System";
    let env = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    vec![
        tw(V, "telemetry", Risk::Safe)
            .rec()
            .dw(LM, data_collection, "AllowTelemetry", 0, None)
            .dw(LM, data_collection, "LimitDiagnosticLogCollection", 1, None)
            .dw(LM, data_collection, "DisableOneSettingsDownloads", 1, None)
            .done(),
        tw(V, "diagtrack_off", Risk::Safe)
            .rec()
            .svc("DiagTrack", StartType::Disabled, StartType::Automatic)
            .svc("dmwappushservice", StartType::Disabled, StartType::Manual)
            .done(),
        tw(V, "advertising_id", Risk::Safe)
            .rec()
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
                "Enabled",
                0,
                Some(1),
            )
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
                "DisabledByGroupPolicy",
                1,
                None,
            )
            .done(),
        tw(V, "tailored_experiences", Risk::Safe)
            .rec()
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Privacy",
                "TailoredExperiencesWithDiagnosticDataEnabled",
                0,
                None,
            )
            .done(),
        tw(V, "activity_history", Risk::Safe)
            .rec()
            .dw(LM, system_policy, "EnableActivityFeed", 0, None)
            .dw(LM, system_policy, "PublishUserActivities", 0, None)
            .dw(LM, system_policy, "UploadUserActivities", 0, None)
            .done(),
        tw(V, "web_search_off", Risk::Safe)
            .rec()
            .dw(
                CU,
                r"Software\Policies\Microsoft\Windows\Explorer",
                "DisableSearchBoxSuggestions",
                1,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\Windows\CurrentVersion\Search",
                "BingSearchEnabled",
                0,
                None,
            )
            .explorer()
            .done(),
        tw(V, "copilot_off", Risk::Safe)
            .rec()
            .min_build(WIN11_22H2)
            .dw(
                CU,
                r"Software\Policies\Microsoft\Windows\WindowsCopilot",
                "TurnOffWindowsCopilot",
                1,
                None,
            )
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot",
                "TurnOffWindowsCopilot",
                1,
                None,
            )
            .dw(CU, ADVANCED, "ShowCopilotButton", 0, None)
            .explorer()
            .done(),
        tw(V, "recall_off", Risk::Safe)
            .rec()
            .min_build(WIN11_24H2)
            .dw(
                CU,
                r"Software\Policies\Microsoft\Windows\WindowsAI",
                "DisableAIDataAnalysis",
                1,
                None,
            )
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI",
                "DisableAIDataAnalysis",
                1,
                None,
            )
            .done(),
        tw(V, "feedback_off", Risk::Safe)
            .rec()
            .dw(CU, r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0, None)
            .dw(LM, data_collection, "DoNotShowFeedbackNotifications", 1, None)
            .done(),
        tw(V, "location_off", Risk::Moderate)
            .sz(
                LM,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location",
                "Value",
                "Deny",
                Some("Allow"),
            )
            .done(),
        tw(V, "typing_data_off", Risk::Safe)
            .rec()
            .dw(CU, r"Software\Microsoft\Input\TIPC", "Enabled", 0, None)
            .dw(
                CU,
                r"Software\Microsoft\InputPersonalization",
                "RestrictImplicitInkCollection",
                1,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\InputPersonalization",
                "RestrictImplicitTextCollection",
                1,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\InputPersonalization\TrainedDataStore",
                "HarvestContacts",
                0,
                None,
            )
            .dw(
                CU,
                r"Software\Microsoft\Personalization\Settings",
                "AcceptedPrivacyPolicy",
                0,
                None,
            )
            .done(),
        tw(V, "telemetry_tasks", Risk::Safe)
            .rec()
            .task_off(r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser")
            .task_off(r"\Microsoft\Windows\Application Experience\ProgramDataUpdater")
            .task_off(r"\Microsoft\Windows\Autochk\Proxy")
            .task_off(r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator")
            .task_off(r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip")
            .task_off(r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector")
            .task_off(r"\Microsoft\Windows\Feedback\Siuf\DmClient")
            .task_off(r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload")
            .done(),
        tw(V, "error_reporting_off", Risk::Safe)
            .dw(
                LM,
                r"SOFTWARE\Microsoft\Windows\Windows Error Reporting",
                "Disabled",
                1,
                None,
            )
            .svc("WerSvc", StartType::Disabled, StartType::Manual)
            .done(),
        tw(V, "app_launch_tracking_off", Risk::Safe)
            .dw(CU, ADVANCED, "Start_TrackProgs", 0, None)
            .done(),
        tw(V, "suggestions_off", Risk::Safe)
            .rec()
            .dw(CU, CDM, "SilentInstalledAppsEnabled", 0, Some(1))
            .dw(CU, CDM, "SystemPaneSuggestionsEnabled", 0, Some(1))
            .dw(CU, CDM, "SoftLandingEnabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-310093Enabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-338388Enabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-338389Enabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-353694Enabled", 0, Some(1))
            .dw(CU, CDM, "SubscribedContent-353696Enabled", 0, Some(1))
            .dw(CU, CDM, "PreInstalledAppsEnabled", 0, Some(1))
            .dw(CU, CDM, "OemPreInstalledAppsEnabled", 0, Some(1))
            .dw(
                LM,
                r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
                "DisableWindowsConsumerFeatures",
                1,
                None,
            )
            .done(),
        tw(V, "cloud_clipboard_off", Risk::Safe)
            .dw(LM, system_policy, "AllowCrossDeviceClipboard", 0, None)
            .done(),
        tw(V, "dev_telemetry_off", Risk::Safe)
            .rec()
            .sz(LM, env, "POWERSHELL_TELEMETRY_OPTOUT", "1", None)
            .sz(LM, env, "DOTNET_CLI_TELEMETRY_OPTOUT", "1", None)
            .done(),
        tw(V, "defender_samples_off", Risk::Moderate)
            .shell(
                vec![Cmd::powershell("Set-MpPreference -SubmitSamplesConsent 2")],
                vec![Cmd::powershell("Set-MpPreference -SubmitSamplesConsent 1")],
                Probe::OutputEquals {
                    cmd: Cmd::powershell("(Get-MpPreference).SubmitSamplesConsent"),
                    expect: "2".into(),
                },
            )
            .done(),
    ]
}
