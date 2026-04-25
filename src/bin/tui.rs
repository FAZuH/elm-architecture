use elm_architecture::model::Model;
use elm_architecture::ui::tui::TuiView;
use elm_architecture::update;
use elm_architecture::view::View;

fn main() {
    let model = Model::init();
    let mut view = TuiView::new();

    view.run(model, update::update);
    println!("Bye.");
}
