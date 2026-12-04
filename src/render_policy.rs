use crate::XrayConfig;

/// Read-only facts the eventual native rendering adapter extracts from a block
/// state while Horizon builds a chunk section mesh.
#[derive(Clone, Copy, Debug)]
pub struct BlockRenderInfo<'a> {
    /// Fully-qualified registry id, e.g. `minecraft:diamond_ore` or `example:ruby_ore`.
    pub namespaced_id: &'a str,
    /// Fully-qualified tags attached to this block, e.g. `c:ores`.
    pub tags: &'a [&'a str],
    /// True for any fluid-bearing state. Water and lava must always be protected;
    /// protecting every fluid also avoids making modded fluids unsafe.
    pub is_fluid: bool,
    /// True when the state owns a block entity; keep such blocks at vanilla opacity.
    pub has_block_entity: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderDecision {
    /// Do not alter this block's normal rendering.
    Vanilla,
    /// Put the background block through the renderer's reduced-opacity path.
    ReducedOpacity { visible_percent: u8 },
}

/// Decide how one block should be rendered.
///
/// Safety precedence is intentional: fluids and block entities are protected
/// before ore selection is considered. Selected ores remain fully visible;
/// every other block is faded only while X-Ray is enabled.
pub fn decide_rendering(config: &XrayConfig, block: BlockRenderInfo<'_>) -> RenderDecision {
    if !config.enabled || block.is_fluid || block.has_block_entity {
        return RenderDecision::Vanilla;
    }

    let selected_by_id = config.ores.contains_block(block.namespaced_id);
    let selected_by_tag = config.ores.contains_any_tag(block.tags.iter().copied());

    if selected_by_id || selected_by_tag {
        RenderDecision::Vanilla
    } else {
        RenderDecision::ReducedOpacity {
            visible_percent: config.opacity_percent(),
        }
    }
}
