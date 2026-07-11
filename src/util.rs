use bevy::prelude::*;

// things that don't really have a specific use but are still neeced
#[derive(Component, Reflect)]
pub struct Alias(pub String);
