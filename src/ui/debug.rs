pub struct UiDebugPlugin;
use crate::{
    debug::DebugEnabled::{self},
    ui::citizen::citizen_popup,
};
use bevy::prelude::*;
impl Plugin for UiDebugPlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(Startup, create_ui.run_if(in_state(DebugEnabled::InDebug)));
    }
}

fn create_ui() -> impl Scene {
    bsn! {
    //         Node {

    //         }
    //         Children {
    //             // @citizen_popup()
    //    }
    }
}
