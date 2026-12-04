use std::collections::BTreeSet;

/// Lowest allowed visible opacity for background blocks.
/// A non-zero floor prevents the X-Ray mode from fully erasing surrounding blocks.
pub const MIN_OPACITY_PERCENT: u8 = 10;

/// Highest allowed visible opacity for background blocks while X-Ray is enabled.
pub const MAX_OPACITY_PERCENT: u8 = 90;

/// Recommended initial value; users can change it through the eventual in-game slider.
pub const DEFAULT_OPACITY_PERCENT: u8 = 30;

/// Ore choices are stored by exact namespaced block IDs and/or registry tags.
/// IDs make one-off modded ores selectable; tags allow families of modded ores
/// to participate without hard-coding a particular mod namespace.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OreSelection {
    block_ids: BTreeSet<String>,
    tags: BTreeSet<String>,
}

impl OreSelection {
    pub fn with_vanilla_defaults() -> Self {
        let ids = [
            "minecraft:coal_ore",
            "minecraft:deepslate_coal_ore",
            "minecraft:copper_ore",
            "minecraft:deepslate_copper_ore",
            "minecraft:iron_ore",
            "minecraft:deepslate_iron_ore",
            "minecraft:gold_ore",
            "minecraft:deepslate_gold_ore",
            "minecraft:redstone_ore",
            "minecraft:deepslate_redstone_ore",
            "minecraft:lapis_ore",
            "minecraft:deepslate_lapis_ore",
            "minecraft:diamond_ore",
            "minecraft:deepslate_diamond_ore",
            "minecraft:emerald_ore",
            "minecraft:deepslate_emerald_ore",
            "minecraft:nether_quartz_ore",
            "minecraft:nether_gold_ore",
            "minecraft:ancient_debris",
        ];

        Self {
            block_ids: ids.into_iter().map(str::to_owned).collect(),
            tags: BTreeSet::new(),
        }
    }

    pub fn select_block(&mut self, namespaced_id: impl Into<String>, selected: bool) {
        let id = namespaced_id.into();
        if selected {
            self.block_ids.insert(id);
        } else {
            self.block_ids.remove(&id);
        }
    }

    pub fn select_tag(&mut self, namespaced_tag: impl Into<String>, selected: bool) {
        let tag = namespaced_tag.into();
        if selected {
            self.tags.insert(tag);
        } else {
            self.tags.remove(&tag);
        }
    }

    pub fn contains_block(&self, namespaced_id: &str) -> bool {
        self.block_ids.contains(namespaced_id)
    }

    pub fn contains_any_tag<'a>(&self, tags: impl IntoIterator<Item = &'a str>) -> bool {
        tags.into_iter().any(|tag| self.tags.contains(tag))
    }

    pub fn block_ids(&self) -> impl Iterator<Item = &str> {
        self.block_ids.iter().map(String::as_str)
    }

    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.tags.iter().map(String::as_str)
    }
}

/// Player-controlled X-Ray settings. UI and persistence are supplied by the
/// Horizon adapter once its exact SDK surface has been verified.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayConfig {
    pub enabled: bool,
    opacity_percent: u8,
    pub ores: OreSelection,
}

impl Default for XrayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            opacity_percent: DEFAULT_OPACITY_PERCENT,
            ores: OreSelection::with_vanilla_defaults(),
        }
    }
}

impl XrayConfig {
    /// Visible opacity for ordinary/background blocks, clamped to 10..=90.
    pub fn opacity_percent(&self) -> u8 {
        self.opacity_percent
    }

    pub fn set_opacity_percent(&mut self, value: u8) {
        self.opacity_percent = value.clamp(MIN_OPACITY_PERCENT, MAX_OPACITY_PERCENT);
    }
}
