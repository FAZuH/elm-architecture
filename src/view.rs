use crate::{model::Model, msg::Msg};

pub trait View {
    fn run(&mut self, model: Model, update_fn: fn(Msg, Model) -> Model);
}
