// SPDX-License-Identifier: GPL-2.0-or-later
//! Plan the settings write against the directory read by this card job.

use psx_mc::{CardJob, Error};
use psx_settings::{CardError, Profile};

pub const SETTINGS_FILE: &str = "BESLES-00000NITRO01";
const SETTINGS_TITLE: &str = "NitroXide Settings";
pub const CARD_JOB_FRAMES: usize =
    psx_mc::FORMAT_FRAMES + psx_mc::queue_frames(psx_settings::MAX_RECORD_LEN);

#[derive(Debug, PartialEq)]
pub enum Plan {
    Queued,
    Canceled,
}

pub fn plan(
    job: &mut CardJob<CARD_JOB_FRAMES>,
    profile: &Profile<9, 0>,
    formatting: bool,
) -> psx_mc::Result<Plan> {
    let plan = job.plan(|card| {
        // Confirmation starts a fresh directory probe. A formatted card in
        // place of the blank one is not the card the player agreed to erase.
        if card.is_formatted()? {
            if formatting {
                return Ok(Plan::Canceled);
            }
        } else if formatting {
            card.format()?;
        } else {
            return Err(Error::NotFormatted);
        }
        psx_settings::save(card, SETTINGS_FILE, SETTINGS_TITLE, profile).map_err(|e| match e {
            CardError::Card(e) => e,
            CardError::Codec(_) => Error::BadContainer,
        })?;
        Ok(Plan::Queued)
    })?;
    if plan == Plan::Canceled {
        // Even an empty successful plan would otherwise enter Drain.
        job.abort();
    }
    Ok(plan)
}
