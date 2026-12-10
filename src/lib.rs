use mod_api::{
    ClientHost,
    Flow,
    Hooks,
    RenderLivingPreEvent,
};

#[derive(Default)]
struct Roostveil;

#[mod_api::horizon_mod]
impl Hooks for Roostveil {
    fn render_living_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderLivingPreEvent<'_>,
    ) -> Flow {
        if event.entity.kind == "minecraft:bat" {
            event.cancelled = true;
        }
        Flow::Continue
    }
}
