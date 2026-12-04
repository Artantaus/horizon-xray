use horizon_xray_core::{
    BlockRenderInfo, RenderDecision, XrayConfig, DEFAULT_OPACITY_PERCENT,
    MAX_OPACITY_PERCENT, MIN_OPACITY_PERCENT, decide_rendering,
};

fn block<'a>(id: &'a str) -> BlockRenderInfo<'a> {
    BlockRenderInfo {
        namespaced_id: id,
        tags: &[],
        is_fluid: false,
        has_block_entity: false,
    }
}

#[test]
fn xray_is_off_by_default() {
    let config = XrayConfig::default();
    assert!(!config.enabled);
    assert_eq!(config.opacity_percent(), DEFAULT_OPACITY_PERCENT);
    assert_eq!(decide_rendering(&config, block("minecraft:stone")), RenderDecision::Vanilla);
}

#[test]
fn ordinary_blocks_use_player_opacity_when_enabled() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    config.set_opacity_percent(45);
    assert_eq!(
        decide_rendering(&config, block("minecraft:stone")),
        RenderDecision::ReducedOpacity { visible_percent: 45 }
    );
}

#[test]
fn selected_vanilla_ore_stays_fully_visible() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    assert_eq!(
        decide_rendering(&config, block("minecraft:diamond_ore")),
        RenderDecision::Vanilla
    );
}

#[test]
fn unselected_ore_is_faded_like_background() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    config.ores.select_block("minecraft:diamond_ore", false);
    assert_eq!(
        decide_rendering(&config, block("minecraft:diamond_ore")),
        RenderDecision::ReducedOpacity { visible_percent: DEFAULT_OPACITY_PERCENT }
    );
}

#[test]
fn water_and_lava_are_never_faded() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    let water = BlockRenderInfo { is_fluid: true, ..block("minecraft:water") };
    let lava = BlockRenderInfo { is_fluid: true, ..block("minecraft:lava") };
    assert_eq!(decide_rendering(&config, water), RenderDecision::Vanilla);
    assert_eq!(decide_rendering(&config, lava), RenderDecision::Vanilla);
}

#[test]
fn block_entities_are_never_faded() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    let chest = BlockRenderInfo { has_block_entity: true, ..block("minecraft:chest") };
    assert_eq!(decide_rendering(&config, chest), RenderDecision::Vanilla);
}

#[test]
fn modded_ores_can_be_selected_by_namespaced_id_or_tag() {
    let mut config = XrayConfig::default();
    config.enabled = true;
    config.ores.select_block("example:ruby_ore", true);
    assert_eq!(
        decide_rendering(&config, block("example:ruby_ore")),
        RenderDecision::Vanilla
    );

    config.ores.select_tag("c:ores/ruby", true);
    let ruby = BlockRenderInfo {
        namespaced_id: "another_mod:deep_ruby_ore",
        tags: &["c:ores", "c:ores/ruby"],
        is_fluid: false,
        has_block_entity: false,
    };
    assert_eq!(decide_rendering(&config, ruby), RenderDecision::Vanilla);
}

#[test]
fn opacity_is_clamped_away_from_invisible_and_opaque_extremes() {
    let mut config = XrayConfig::default();
    config.set_opacity_percent(0);
    assert_eq!(config.opacity_percent(), MIN_OPACITY_PERCENT);
    config.set_opacity_percent(100);
    assert_eq!(config.opacity_percent(), MAX_OPACITY_PERCENT);
}
