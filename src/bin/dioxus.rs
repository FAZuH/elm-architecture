use elm_architecture::model::Model;
use elm_architecture::ui::dioxus_view::DioxusView;
use elm_architecture::update;
use elm_architecture::view::View;

fn main() {
    let model = Model::init();
    let mut view = DioxusView::new();

    view.run(model, update::update);
    println!("Bye.");
}
