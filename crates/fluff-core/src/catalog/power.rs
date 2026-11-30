use super::*;
use crate::model::Category::Power as W;

pub const ULTIMATE_SOURCE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
/// Fixed GUID of the FluffOS copy of the Ultimate Performance plan.
pub const FLUFF_ULTIMATE: &str = "ff1ff05e-b7e0-4a11-9e7a-0b17e5f1ff00";
pub const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

const SUB_PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const SUB_USB: &str = "2a737441-1930-4402-8d77-b2bebba308a3";
const SUB_PCIE: &str = "501a4d13-42af-4429-9fd1-a8218c268e20";
const SUB_DISK: &str = "0012ee47-9041-4b5d-9b77-535fba8b1442";

pub(super) fn tweaks() -> Vec<Tweak> {
    vec![
        tw(W, "ultimate_plan", Risk::Moderate)
            .plan(PowerPlan {
                source: ULTIMATE_SOURCE.into(),
                guid: FLUFF_ULTIMATE.into(),
                name: "FluffOS Ultimate".into(),
                fallback: BALANCED.into(),
            })
            .done(),
        tw(W, "throttling_off", Risk::Moderate)
            .dw(
                LM,
                r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
                "PowerThrottlingOff",
                1,
                None,
            )
            .reboot()
            .done(),
        tw(W, "usb_suspend_off", Risk::Safe)
            .rec()
            .power(SUB_USB, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", 0, None, (1, 1))
            .done(),
        tw(W, "pcie_aspm_off", Risk::Safe)
            .power(SUB_PCIE, "ee12f906-d277-404b-b6da-e5fa1a576df5", 0, None, (1, 2))
            .done(),
        tw(W, "cpu_min_100", Risk::Moderate)
            .power(SUB_PROCESSOR, "893dee8e-2bef-41e0-89c6-b55d0929964c", 100, None, (5, 5))
            .done(),
        tw(W, "core_parking_off", Risk::Moderate)
            .power(
                SUB_PROCESSOR,
                "0cc5b647-c1df-4637-891a-dec35c318583",
                100,
                None,
                (10, 10),
            )
            .done(),
        tw(W, "disk_never_sleep", Risk::Safe)
            .rec()
            .power(SUB_DISK, "6738e2c4-e8a5-4a42-b16a-e040e769756e", 0, None, (1200, 600))
            .done(),
    ]
}
