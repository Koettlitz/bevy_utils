use bevy_asset::{Asset, Handle};
use bevy_elf::{FromDef, HasResolver};

#[derive(FromDef)]
#[allow(unused)]
struct Node<A: Asset + HasResolver> {
    asset: Handle<A>,
    count: u32,
}

fn main() {}
