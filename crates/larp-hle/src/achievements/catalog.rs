//! Clean-room achievement metadata catalog and user TSV override support.
//!
//! Built-in titles and descriptions are original clean-room English summaries.
//! Numeric progress denominators (`max_value`) for the 55-entry catalog match
//! the title's achievement manager table (IDs `1..=54` plus synthetic completion
//! award `1000`). Users may also drop `<data>/<title_id>/achievements-catalog.tsv`
//! beside `achievements.json` to localize or override titles and descriptions.

use std::collections::BTreeMap;
use std::path::Path;

use larp_ingame_ui::achievements::AchievementTier;

/// Known Xbox Series TitleIds for the 55-entry Leonida / Vice City catalog.
pub const PRIMARY_TITLE_IDS: &[u32] = &[0x7952_987A, 0x2053_159A];
/// Synthetic completionist achievement unlocked once base IDs `1..=54` hit 100%.
pub const PLATINUM_ID: u32 = 1000;
/// Base achievement count required to unlock `PLATINUM_ID`.
pub const BASE_COUNT: u32 = 54;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub gamerscore: u16,
    pub tier: AchievementTier,
    pub max_value: u32,
    pub hidden: bool,
}

#[derive(Clone, Copy)]
struct StaticEntry {
    id: u32,
    title: &'static str,
    description: &'static str,
    gamerscore: u16,
    tier: AchievementTier,
    max_value: u32,
    hidden: bool,
}

const fn entry(
    id: u32,
    title: &'static str,
    description: &'static str,
    gamerscore: u16,
    tier: AchievementTier,
    max_value: u32,
    hidden: bool,
) -> StaticEntry {
    StaticEntry {
        id,
        title,
        description,
        gamerscore,
        tier,
        max_value,
        hidden,
    }
}

/// Clean-room 55-entry catalog (`1..=54` summing to 1000G + `1000` Mythic 0G).
/// Tier breakdown: 46 Bronze (640G), 6 Silver (210G), 2 Gold (150G), 1 Mythic (0G).
const BUILTIN_CATALOG: [StaticEntry; 55] = [
    entry(1, "A Long Road", "Reach 100% completion.", 100, AchievementTier::Gold, 100, false),
    entry(2, "Cunning Stunts", "Complete any 250 stunts.", 40, AchievementTier::Silver, 250, false),
    entry(3, "The Shootist", "Earn gold in all shooting range challenges.", 40, AchievementTier::Silver, 42, false),
    entry(4, "Maximum Withdrawal", "Rob 5 bank vaults and get away.", 40, AchievementTier::Silver, 5, false),
    entry(5, "Strangers & Freaks", "Complete 8 Strangers and Freaks mission strands.", 30, AchievementTier::Silver, 8, false),
    entry(6, "Don't Touch My Deck", "Complete 3 collectible card sets.", 30, AchievementTier::Silver, 3, false),
    entry(7, "You WAiNKer!", "Use WAiNK at 100 locations.", 30, AchievementTier::Silver, 100, false),
    entry(8, "Master of None", "Try all 9 activity types.", 20, AchievementTier::Bronze, 9, false),
    entry(9, "Earn Cash, Not Kudos", "Win races at 20 locations.", 20, AchievementTier::Bronze, 20, false),
    entry(10, "Hot Together", "Lose a 4-star wanted level with your partner.", 20, AchievementTier::Bronze, 1, false),
    entry(11, "Retail Therapy", "Rob 3 shops in a row with your partner while wanted.", 20, AchievementTier::Bronze, 3, false),
    entry(12, "Whip It Good", "Discover 100 different vehicles.", 20, AchievementTier::Bronze, 100, false),
    entry(13, "The Goodtime State", "Explore all of Leonida.", 20, AchievementTier::Bronze, 1, false),
    entry(14, "Pest Control", "Rob an operation from each gang.", 20, AchievementTier::Bronze, 9, false),
    entry(15, "Dime on the Dollar", "Launder $250,000 in marked bills.", 20, AchievementTier::Bronze, 250000, false),
    entry(16, "Top Fun", "Win a Top Fun drone race at every location.", 15, AchievementTier::Bronze, 14, false),
    entry(17, "Treat Yo Self", "Spend $100,000 in shops.", 15, AchievementTier::Bronze, 100000, false),
    entry(18, "Little Boxes", "Buy all 8 garages.", 15, AchievementTier::Bronze, 8, false),
    entry(19, "On the Spot", "Register 10 vehicles through Moses.", 15, AchievementTier::Bronze, 10, false),
    entry(20, "Baited My Tackle", "Beat Cal in a fishing challenge.", 10, AchievementTier::Bronze, 1, false),
    entry(21, "Stick Fiddler", "Finish an in-game video game.", 10, AchievementTier::Bronze, 1, false),
    entry(22, "Positive Mental Attitude", "Meditate at all 18 spots.", 10, AchievementTier::Bronze, 18, false),
    entry(23, "Gunslinger", "Take down 5 enemies in one Combat Focus.", 10, AchievementTier::Bronze, 5, false),
    entry(24, "Sneakthief", "Rob a jewelry store without being spotted.", 10, AchievementTier::Bronze, 1, false),
    entry(25, "A Classic Blitz Play", "Rob an armored truck and escape.", 10, AchievementTier::Bronze, 1, false),
    entry(26, "One Last Thing", "Complete 50 challenges.", 5, AchievementTier::Bronze, 50, false),
    entry(27, "Road to Rehabilitation", "Complete Andy's final mission.", 15, AchievementTier::Bronze, 1, true),
    entry(28, "This Was No Boat Accident", "Complete Kenton's final mission.", 15, AchievementTier::Bronze, 1, true),
    entry(29, "The Lone Rider", "Complete Billy's final mission.", 15, AchievementTier::Bronze, 1, true),
    entry(30, "Supply & Demand", "Complete Randy's final mission.", 20, AchievementTier::Bronze, 1, true),
    entry(31, "Spin On This!", "Complete Tyrone's final mission.", 15, AchievementTier::Bronze, 1, true),
    entry(32, "Fair Game", "Hunt a unique animal for Brett.", 15, AchievementTier::Bronze, 1, true),
    entry(33, "Catch Me If You Can", "Make an unscheduled takeoff at Vice City International Airport.", 10, AchievementTier::Bronze, 1, true),
    entry(34, "Challenging Tank", "Steal a tank at Mile Zero Air Station and fight with it.", 10, AchievementTier::Bronze, 1, true),
    entry(35, "In the Beginning", "Drink an Apple Martini at the Ocean View rooftop bar.", 5, AchievementTier::Bronze, 1, true),
    entry(36, "Capital Offense", "Drive the showroom Banshee through the window.", 5, AchievementTier::Bronze, 1, true),
    entry(37, "Let's Go Bowling", "Take 3 valuables from Kingpin Bowling.", 5, AchievementTier::Bronze, 3, true),
    entry(38, "Personal Best", "Max Strength for both characters.", 5, AchievementTier::Bronze, 2, true),
    entry(39, "Actions Speak Louder", "Make 500 Criminal Profile choices.", 5, AchievementTier::Bronze, 500, true),
    entry(40, "Bad Luck, I Guess", "Rob the Little Cuba Payday Loans again as Lucia and escape on foot.", 5, AchievementTier::Bronze, 2, true),
    entry(41, "The Truth Is Out There", "Witness a UFO abduction near the Starlet Motel.", 5, AchievementTier::Bronze, 1, true),
    entry(42, "Ten Pin", "Kick 10 people from a bike in 60 seconds.", 5, AchievementTier::Bronze, 10, true),
    entry(43, "Just Like Paradise", "Complete Gone Fishing.", 5, AchievementTier::Bronze, 1, true),
    entry(44, "Trust", "Complete Breakfast Run.", 10, AchievementTier::Bronze, 1, true),
    entry(45, "Paradise Lost", "Complete Chapter 1.", 20, AchievementTier::Bronze, 1, true),
    entry(46, "T**s Ass Drug Money", "Complete Chapter 2.", 20, AchievementTier::Bronze, 1, true),
    entry(47, "Vice City, Baby!", "Complete Chapter 3.", 20, AchievementTier::Bronze, 1, true),
    entry(48, "Break the Bank", "Complete The Cartel Heist.", 25, AchievementTier::Bronze, 1, true),
    entry(49, "Family Matters", "Complete Child's Play.", 15, AchievementTier::Bronze, 1, true),
    entry(50, "DWNFALL", "Complete Headliners.", 15, AchievementTier::Bronze, 1, true),
    entry(51, "Hi-Jacked", "Complete VCIA Takedown.", 25, AchievementTier::Bronze, 1, true),
    entry(52, "Snow Storm", "Complete Operation Savage Glory.", 25, AchievementTier::Bronze, 1, true),
    entry(53, "Top Of The World, Ma", "Complete Chapter 4.", 20, AchievementTier::Bronze, 1, true),
    entry(54, "You Gotta Know When to Get Off", "Complete the final story mission.", 50, AchievementTier::Gold, 1, true),
    entry(PLATINUM_ID, "Vice Got a Price!", "Unlock every other trophy.", 0, AchievementTier::Mythic, 54, false),
];

/// Canonical FNV-1a 64-bit parity fingerprint over all 55 built-in catalog entries
/// `(id, gamerscore, tier, hidden, max_value, title, description)`.
/// Must match `apps/larp-launcher/src/achievements.rs::CANONICAL_CATALOG_FNV1A_64`.
pub const CANONICAL_CATALOG_FNV1A_64: u64 = 0x552898e9fe6fbb94;

fn fnv1a_64_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn tier_tag(tier: AchievementTier) -> u8 {
    match tier {
        AchievementTier::Bronze => 0,
        AchievementTier::Silver => 1,
        AchievementTier::Gold => 2,
        AchievementTier::Mythic => 3,
    }
}

/// Computes the deterministic FNV-1a 64-bit parity fingerprint of `BUILTIN_CATALOG`.
pub fn builtin_catalog_fingerprint() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for item in &BUILTIN_CATALOG {
        h = fnv1a_64_update(h, &item.id.to_le_bytes());
        h = fnv1a_64_update(h, &u32::from(item.gamerscore).to_le_bytes());
        h = fnv1a_64_update(h, &[tier_tag(item.tier), u8::from(item.hidden)]);
        h = fnv1a_64_update(h, &item.max_value.to_le_bytes());
        h = fnv1a_64_update(h, &(item.title.len() as u32).to_le_bytes());
        h = fnv1a_64_update(h, item.title.as_bytes());
        h = fnv1a_64_update(h, &(item.description.len() as u32).to_le_bytes());
        h = fnv1a_64_update(h, item.description.as_bytes());
    }
    h
}

/// Returns whether `title_id` uses the built-in 55-entry catalog.
pub fn is_primary_title(title_id: u32) -> bool {
    PRIMARY_TITLE_IDS.contains(&title_id)
}

/// Active metadata catalog for a title, optionally merged with a user TSV override.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub has_platinum: bool,
    entries: BTreeMap<u32, CatalogEntry>,
}

impl Catalog {
    /// Builds the default catalog for `title_id`, applying an optional TSV override file.
    pub fn for_title(title_id: u32, override_tsv: Option<&Path>) -> Self {
        let mut catalog = if is_primary_title(title_id) {
            Self::builtin_primary()
        } else {
            Self {
                has_platinum: false,
                entries: BTreeMap::new(),
            }
        };
        if let Some(path) = override_tsv
            && let Ok(text) = std::fs::read_to_string(path)
        {
            catalog.apply_tsv(&text);
        }
        catalog
    }

    pub fn builtin_primary() -> Self {
        let mut entries = BTreeMap::new();
        for item in BUILTIN_CATALOG {
            entries.insert(
                item.id,
                CatalogEntry {
                    id: item.id,
                    title: item.title.to_owned(),
                    description: item.description.to_owned(),
                    gamerscore: item.gamerscore,
                    tier: item.tier,
                    max_value: item.max_value,
                    hidden: item.hidden,
                },
            );
        }
        Self {
            has_platinum: true,
            entries,
        }
    }

    /// Parses a tab-separated override file:
    /// `id\ttitle\tdescription[\tgamerscore[\ttier[\thidden[\tmax_value]]]]`
    pub fn apply_tsv(&mut self, text: &str) {
        for raw_line in text.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 2 {
                continue;
            }
            let Ok(id) = cols[0].trim().parse::<u32>() else {
                continue; // Skips header rows such as `id\ttitle\tdescription`.
            };
            if id == 0 || id > 4096 {
                continue;
            }
            let title = cols[1].trim();
            if title.is_empty() {
                continue;
            }
            let desc = cols.get(2).map(|s| s.trim()).unwrap_or("");
            let existing = self.entries.get(&id).cloned();
            let gamerscore = cols
                .get(3)
                .and_then(|s| s.trim().parse::<u16>().ok())
                .or_else(|| existing.as_ref().map(|e| e.gamerscore))
                .unwrap_or(0);
            let tier = cols
                .get(4)
                .and_then(|s| parse_tier(s))
                .or_else(|| existing.as_ref().map(|e| e.tier))
                .unwrap_or(AchievementTier::Bronze);
            let hidden = cols
                .get(5)
                .and_then(|s| parse_bool(s))
                .or_else(|| existing.as_ref().map(|e| e.hidden))
                .unwrap_or(false);
            let max_value = cols
                .get(6)
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|&v| v > 0)
                .or_else(|| existing.as_ref().map(|e| e.max_value))
                .unwrap_or(1);
            let description = if desc.is_empty() {
                existing
                    .map(|e| e.description)
                    .unwrap_or_else(|| "Unlocked via title progress.".to_owned())
            } else {
                desc.to_owned()
            };
            self.entries.insert(
                id,
                CatalogEntry {
                    id,
                    title: title.to_owned(),
                    description,
                    gamerscore,
                    tier,
                    max_value,
                    hidden,
                },
            );
            if id == PLATINUM_ID {
                self.has_platinum = true;
            }
        }
    }

    pub fn get(&self, id: u32) -> Option<&CatalogEntry> {
        self.entries.get(&id)
    }

    /// Resolves metadata for `id`, synthesizing a clean generic fallback for unknown titles/IDs.
    pub fn resolve(&self, id: u32) -> CatalogEntry {
        if let Some(found) = self.entries.get(&id) {
            return found.clone();
        }
        CatalogEntry {
            id,
            title: format!("Achievement #{id}"),
            description: "Unlocked via title progress.".to_owned(),
            gamerscore: 0,
            tier: AchievementTier::Bronze,
            max_value: 1,
            hidden: false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &CatalogEntry> {
        self.entries.values()
    }

    pub fn base_total_count(&self) -> u16 {
        if self.has_platinum {
            BASE_COUNT as u16
        } else {
            self.entries.keys().filter(|&&id| id != PLATINUM_ID).count() as u16
        }
    }

    pub fn total_gamerscore(&self) -> u32 {
        self.entries
            .values()
            .filter(|e| e.id != PLATINUM_ID)
            .map(|e| u32::from(e.gamerscore))
            .sum()
    }
}

fn parse_tier(raw: &str) -> Option<AchievementTier> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "bronze" | "standard" | "common" => Some(AchievementTier::Bronze),
        "silver" => Some(AchievementTier::Silver),
        "gold" | "rare" => Some(AchievementTier::Gold),
        "mythic" | "platinum" => Some(AchievementTier::Mythic),
        _ => None,
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" | "hidden" | "secret" => Some(true),
        "0" | "false" | "no" | "off" | "visible" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_has_55_entries_1000g_and_verified_max_values() {
        let cat = Catalog::builtin_primary();
        assert_eq!(cat.entries.len(), 55);
        assert!(cat.has_platinum);
        for id in 1..=BASE_COUNT {
            assert!(cat.get(id).is_some(), "missing base id {id}");
        }
        let plat = cat.get(PLATINUM_ID).expect("missing platinum id 1000");
        assert_eq!(plat.gamerscore, 0);
        assert_eq!(plat.tier, AchievementTier::Mythic);
        assert_eq!(plat.max_value, BASE_COUNT);
        assert_eq!(cat.total_gamerscore(), 1000);

        let verified_targets: &[(u32, u32)] = &[
            (1, 100),
            (2, 250),
            (3, 42),
            (4, 5),
            (5, 8),
            (6, 3),
            (7, 100),
            (8, 9),
            (9, 20),
            (11, 3),
            (12, 100),
            (14, 9),
            (15, 250_000),
            (16, 14),
            (17, 100_000),
            (18, 8),
            (19, 10),
            (22, 18),
            (23, 5),
            (26, 50),
            (37, 3),
            (38, 2),
            (39, 500),
            (40, 2),
            (42, 10),
        ];
        for &(id, expected_max) in verified_targets {
            assert_eq!(cat.get(id).unwrap().max_value, expected_max, "id {id}");
        }
    }

    #[test]
    fn canonical_catalog_parity_fingerprint_and_tier_sums() {
        let mut bronze_count = 0usize;
        let mut silver_count = 0usize;
        let mut gold_count = 0usize;
        let mut mythic_count = 0usize;
        let mut bronze_gs = 0u32;
        let mut silver_gs = 0u32;
        let mut gold_gs = 0u32;
        let mut mythic_gs = 0u32;

        for item in &BUILTIN_CATALOG {
            match item.tier {
                AchievementTier::Bronze => {
                    bronze_count += 1;
                    bronze_gs += u32::from(item.gamerscore);
                }
                AchievementTier::Silver => {
                    silver_count += 1;
                    silver_gs += u32::from(item.gamerscore);
                }
                AchievementTier::Gold => {
                    gold_count += 1;
                    gold_gs += u32::from(item.gamerscore);
                }
                AchievementTier::Mythic => {
                    mythic_count += 1;
                    mythic_gs += u32::from(item.gamerscore);
                }
            }
        }

        assert_eq!((bronze_count, silver_count, gold_count, mythic_count), (46, 6, 2, 1));
        assert_eq!((gold_gs, silver_gs, bronze_gs, mythic_gs), (150, 210, 640, 0));
        assert_eq!(gold_gs + silver_gs + bronze_gs + mythic_gs, 1000);
        assert_eq!(
            builtin_catalog_fingerprint(),
            CANONICAL_CATALOG_FNV1A_64,
            "engine BUILTIN_CATALOG drifted from canonical parity fingerprint"
        );
    }

    #[test]
    fn unknown_title_falls_back_and_tsv_overrides_apply() {
        let mut cat = Catalog::for_title(0x1234_5678, None);
        assert!(!cat.has_platinum);
        let generic = cat.resolve(7);
        assert_eq!(generic.title, "Achievement #7");
        assert_eq!(generic.max_value, 1);

        cat.apply_tsv("id\ttitle\tdescription\tgamerscore\ttier\thidden\tmax_value\n7\tCustom Title\tCustom desc\t25\tgold\ttrue\t12\n");
        let overridden = cat.resolve(7);
        assert_eq!(overridden.title, "Custom Title");
        assert_eq!(overridden.description, "Custom desc");
        assert_eq!(overridden.gamerscore, 25);
        assert_eq!(overridden.tier, AchievementTier::Gold);
        assert!(overridden.hidden);
        assert_eq!(overridden.max_value, 12);
    }
}
