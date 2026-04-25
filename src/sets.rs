use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactorySet {
    TickAdvance,
    InserterLogic,
    ProductionLogic,
    BeltLogistics,
}
