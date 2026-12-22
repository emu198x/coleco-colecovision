//! The published dumps of the ColecoVision firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `coleco` and `colecop`.
//! `emu198x-shell` finds a chip by them whatever its file is called, on its own
//! or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{BIOS_FIRMWARE_ID, Model};

const NTSC_BIOS: DumpPart = DumpPart::whole(
    "313_10031-4005_73108a.u2",
    0x2000,
    "45bedc4cbdeac66c7df59e9e599195c778d86a92",
);
const PAL_BIOS: DumpPart = DumpPart::whole(
    "r72114a_8317.u2",
    0x2000,
    "160077afb139943725c634d6539898db59f33657",
);

const NTSC: &[KnownFirmware] = &[KnownFirmware::new(BIOS_FIRMWARE_ID, &[NTSC_BIOS])];
const PAL: &[KnownFirmware] = &[
    KnownFirmware::new(BIOS_FIRMWARE_ID, &[PAL_BIOS]),
    KnownFirmware::new(BIOS_FIRMWARE_ID, &[NTSC_BIOS]),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::CvNtsc => NTSC,
        Model::CvPal => PAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x2000, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
