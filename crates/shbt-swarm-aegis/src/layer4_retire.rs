//! AEGIS Layer 4 Visible TMSV Retirement Bridge (Release v10.300 / ABI v20.0)
//! Formally demotes legacy Layer 4 visible 21.715 dB TMSV optics to Tier B/C cold standby
//! once `Dark-Sense` locks at `tier_b_tmsv_retired_flag == 1` (sigma_EM == 0, ||Theta||_inf <= 1e-19).

#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AegisLayer4State {
    TierBVisibleTmsvStandby = 0,
    TierADarkSensePrimary = 1,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct AegisLayer4RetirementAudit {
    pub state: AegisLayer4State,
    pub tier_b_tmsv_retired_flag: u32,
    pub visible_tmsv_power_w: f64,
    pub dark_sense_theta_inf: f64,
    pub dark_sense_sigma_em_m2: f64,
}

/// Transition AEGIS Layer 4 from visible TMSV optics to `Dark-Sense` Tier A primary.
pub fn retire_aegis_layer4_tmsv(
    dark_sense_locked: bool,
    dark_sense_theta_inf: f64,
    dark_sense_sigma_em_m2: f64,
) -> AegisLayer4RetirementAudit {
    let can_retire =
        dark_sense_locked && dark_sense_theta_inf <= 1.0e-19 && dark_sense_sigma_em_m2 == 0.0;
    if can_retire {
        AegisLayer4RetirementAudit {
            state: AegisLayer4State::TierADarkSensePrimary,
            tier_b_tmsv_retired_flag: 1,
            visible_tmsv_power_w: 0.0,
            dark_sense_theta_inf,
            dark_sense_sigma_em_m2,
        }
    } else {
        AegisLayer4RetirementAudit {
            state: AegisLayer4State::TierBVisibleTmsvStandby,
            tier_b_tmsv_retired_flag: 0,
            visible_tmsv_power_w: 120.0,
            dark_sense_theta_inf,
            dark_sense_sigma_em_m2,
        }
    }
}
