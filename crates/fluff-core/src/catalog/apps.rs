use super::*;
use crate::model::Category::Apps as A;

/// (id, risk, packages)
const APPS: &[(&str, Risk, &[&str])] = &[
    ("bing_news", Risk::Safe, &["Microsoft.BingNews"]),
    ("bing_weather", Risk::Safe, &["Microsoft.BingWeather"]),
    ("bing_search", Risk::Safe, &["Microsoft.BingSearch"]),
    ("get_help", Risk::Safe, &["Microsoft.GetHelp"]),
    ("tips", Risk::Safe, &["Microsoft.Getstarted"]),
    ("solitaire", Risk::Safe, &["Microsoft.MicrosoftSolitaireCollection"]),
    ("feedback_hub", Risk::Safe, &["Microsoft.WindowsFeedbackHub"]),
    ("office_hub", Risk::Safe, &["Microsoft.MicrosoftOfficeHub"]),
    ("clipchamp", Risk::Safe, &["Clipchamp.Clipchamp"]),
    ("power_automate", Risk::Safe, &["Microsoft.PowerAutomateDesktop"]),
    ("cortana", Risk::Safe, &["Microsoft.549981C3F5F10"]),
    ("people", Risk::Safe, &["Microsoft.People"]),
    ("todo", Risk::Moderate, &["Microsoft.Todos"]),
    ("maps", Risk::Moderate, &["Microsoft.WindowsMaps"]),
    ("movies", Risk::Moderate, &["Microsoft.ZuneVideo"]),
    ("teams", Risk::Moderate, &["MSTeams", "MicrosoftTeams"]),
    ("outlook_new", Risk::Moderate, &["Microsoft.OutlookForWindows"]),
    ("phone_link", Risk::Moderate, &["Microsoft.YourPhone"]),
    ("quick_assist", Risk::Moderate, &["MicrosoftCorporationII.QuickAssist"]),
    ("dev_home", Risk::Safe, &["Microsoft.Windows.DevHome"]),
    ("family", Risk::Safe, &["MicrosoftCorporationII.MicrosoftFamily"]),
    ("copilot_app", Risk::Safe, &["Microsoft.Copilot"]),
    ("sound_recorder", Risk::Moderate, &["Microsoft.WindowsSoundRecorder"]),
    ("alarms", Risk::Moderate, &["Microsoft.WindowsAlarms"]),
    ("sticky_notes", Risk::Moderate, &["Microsoft.MicrosoftStickyNotes"]),
    (
        "xbox_apps",
        Risk::Moderate,
        &[
            "Microsoft.GamingApp",
            "Microsoft.Xbox.TCUI",
            "Microsoft.XboxSpeechToTextOverlay",
        ],
    ),
];

const ONEDRIVE_SETUP: &str = "$p = \"$env:SystemRoot\\System32\\OneDriveSetup.exe\"; \
     if (-not (Test-Path $p)) { $p = \"$env:SystemRoot\\SysWOW64\\OneDriveSetup.exe\" }";

pub(super) fn tweaks() -> Vec<Tweak> {
    let mut out: Vec<Tweak> = APPS
        .iter()
        .map(|(id, risk, pkgs)| {
            pkgs.iter()
                .fold(tw(A, id, *risk), |b, p| b.appx(p))
                .done()
        })
        .collect();
    out.push(
        tw(A, "onedrive", Risk::Moderate)
            .shell(
                vec![Cmd::powershell(&format!(
                    "Stop-Process -Name OneDrive -Force -ErrorAction SilentlyContinue; {ONEDRIVE_SETUP}; \
                     Start-Process $p -ArgumentList '/uninstall' -Wait"
                ))],
                vec![Cmd::powershell(&format!(
                    "{ONEDRIVE_SETUP}; Start-Process $p -Wait"
                ))],
                Probe::PathAbsent(r"%LOCALAPPDATA%\Microsoft\OneDrive\OneDrive.exe".into()),
            )
            .done(),
    );
    out
}
