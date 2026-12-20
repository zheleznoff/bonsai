use crate::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonsaiStyle {
    Chokkan,
    Moyogi,
    Shakan,
    Fukinagashi,
    Bunjingi,
    HanKengai,
    Hokidachi,
}

impl BonsaiStyle {
    pub const ALL: &'static [BonsaiStyle] = &[
        BonsaiStyle::Moyogi,
        BonsaiStyle::Chokkan,
        BonsaiStyle::Shakan,
        BonsaiStyle::Fukinagashi,
        BonsaiStyle::Bunjingi,
        BonsaiStyle::HanKengai,
        BonsaiStyle::Hokidachi,
    ];

    pub fn id(self) -> &'static str {
        match self {
            BonsaiStyle::Chokkan => "chokkan",
            BonsaiStyle::Moyogi => "moyogi",
            BonsaiStyle::Shakan => "shakan",
            BonsaiStyle::Fukinagashi => "fukinagashi",
            BonsaiStyle::Bunjingi => "bunjingi",
            BonsaiStyle::HanKengai => "han-kengai",
            BonsaiStyle::Hokidachi => "hokidachi",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            BonsaiStyle::Chokkan => "Chokkan (Formal Upright)",
            BonsaiStyle::Moyogi => "Moyogi (Informal Upright)",
            BonsaiStyle::Shakan => "Shakan (Slanting)",
            BonsaiStyle::Fukinagashi => "Fukinagashi (Windswept)",
            BonsaiStyle::Bunjingi => "Bunjingi (Literati)",
            BonsaiStyle::HanKengai => "Han-Kengai (Semi-Cascade)",
            BonsaiStyle::Hokidachi => "Hokidachi (Broom)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BonsaiStyle::Chokkan => "chokkan",
            BonsaiStyle::Moyogi => "moyogi",
            BonsaiStyle::Shakan => "shakan",
            BonsaiStyle::Fukinagashi => "fukinagashi",
            BonsaiStyle::Bunjingi => "bunjingi",
            BonsaiStyle::HanKengai => "han-kengai",
            BonsaiStyle::Hokidachi => "hokidachi",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            BonsaiStyle::Chokkan => "Straight vertical trunk with uniform taper and balanced scalene pads",
            BonsaiStyle::Moyogi => "Graceful S-curved trunk with branches strictly on the outside of bends",
            BonsaiStyle::Shakan => "Slanting trunk anchored by strong opposing nebari surface roots",
            BonsaiStyle::Fukinagashi => "Dramatic windswept form with trunk and all boughs streaming one way",
            BonsaiStyle::Bunjingi => "Slender calligraphic literati trunk with sparse airy crown clouds",
            BonsaiStyle::HanKengai => "Semi-cascade bough arcing gracefully over the rim of a deep pot",
            BonsaiStyle::Hokidachi => "Upright trunk fanning into a domed broom canopy of ramified twigs",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn random(rng: &mut Rng) -> Self {
        let roll = rng.f32();
        if roll < 0.34 {
            BonsaiStyle::Moyogi
        } else if roll < 0.54 {
            BonsaiStyle::Chokkan
        } else if roll < 0.70 {
            BonsaiStyle::Hokidachi
        } else if roll < 0.82 {
            BonsaiStyle::Shakan
        } else if roll < 0.90 {
            BonsaiStyle::HanKengai
        } else if roll < 0.95 {
            BonsaiStyle::Bunjingi
        } else {
            BonsaiStyle::Fukinagashi
        }
    }

    pub fn parse(input: &str) -> Option<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "chokkan" | "upright" | "formal" => Some(BonsaiStyle::Chokkan),
            "moyogi" | "informal" => Some(BonsaiStyle::Moyogi),
            "shakan" | "slanting" | "slant" => Some(BonsaiStyle::Shakan),
            "fukinagashi" | "windswept" | "wind" => Some(BonsaiStyle::Fukinagashi),
            "bunjingi" | "literati" => Some(BonsaiStyle::Bunjingi),
            "han-kengai" | "hankengai" | "semi-cascade" | "cascade" => Some(BonsaiStyle::HanKengai),
            "hokidachi" | "broom" => Some(BonsaiStyle::Hokidachi),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_styles_and_aliases() {
        for &style in BonsaiStyle::ALL {
            assert_eq!(BonsaiStyle::parse(style.id()), Some(style));
        }
        assert_eq!(BonsaiStyle::parse("windswept"), Some(BonsaiStyle::Fukinagashi));
        assert_eq!(BonsaiStyle::parse("literati"), Some(BonsaiStyle::Bunjingi));
        assert_eq!(BonsaiStyle::parse("semi-cascade"), Some(BonsaiStyle::HanKengai));
        assert_eq!(BonsaiStyle::parse("unknown"), None);
    }
}
