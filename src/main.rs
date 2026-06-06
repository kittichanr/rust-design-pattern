use rust_design_pattern::patterns::adapter::adaptee::SpecificTarget;
use rust_design_pattern::patterns::adapter::adapter::TargetAdapter;
use rust_design_pattern::patterns::adapter::target::OrdinaryTarget;
use rust_design_pattern::patterns::adapter::target::Target;
use rust_design_pattern::patterns::facade::wallet_facade::WalletFacade;
use rust_design_pattern::patterns::factory::maze_game::game::run;
use rust_design_pattern::patterns::factory::maze_game::magic_maze::MagicMaze;
use rust_design_pattern::patterns::factory::maze_game::ordinary_maze::OrdinaryMaze;
use rust_design_pattern::patterns::iterator::users::UserCollection;
use rust_design_pattern::patterns::singleton::local::change;
use rust_design_pattern::patterns::singleton::mutex::ARRAY;
use rust_design_pattern::patterns::singleton::mutex::do_a_call;

use crate::patterns::builder::Builder;
use crate::patterns::builder::concreate::car::CarBuilder;
use crate::patterns::builder::concreate::car_manual::CarManualBuilder;
use crate::patterns::builder::director::Director;
use crate::patterns::builder::products::car::Car;
use crate::patterns::builder::products::car_manual::Manual;
use crate::patterns::composite::Component;
use crate::patterns::composite::File;
use crate::patterns::composite::Folder;
use crate::patterns::factory::dialog::init::initialize;
use crate::patterns::iterator;
use crate::patterns::observer::editor;
use crate::patterns::observer::editor::Editor;
use crate::patterns::observer::observer::Event;
use crate::patterns::strategy::*;
use crate::patterns::strategy_fn::{
    Navigator as NavigatorFn, public_transport_strategy, walking_strategy,
};

mod patterns;

// Creational design patterns - provide various object creation mechanisms, which increase flexibility and reuse of existing code. -> สร้าง objects หลายๆอัน
// Structural design patterns - explain how to assemble objects and classes into larger structures, while keeping these structures flexible and efficient. -> สร้าง objects จาก class ที่ทำงานร่วมกันกับ class อื่นๆ
// Behavioral design patterns - are concerned with algorithms and the assignment of responsibilities between objects. -> ใช้ objects 2 ตัวขึ้นไปทำงานร่วมกัน ที่มาจากต่าง classes

fn main() {
    // -------------------- Strategy pattern
    // https://refactoring.guru/design-patterns/strategy

    // let navigator = Navigator::new(WalkingStrategy);
    // navigator.route("Home", "Work");
    // navigator.route("Club", "Work");

    // let navigator = Navigator::new(PublicTransportStrategy);
    // navigator.route("Home", "Club");
    // navigator.route("Club", "Work");

    // let navigator = NavigatorFn::new(walking_strategy);
    // navigator.route("Home", "Club");
    // navigator.route("Club", "Work");

    // let navigator = NavigatorFn::new(public_transport_strategy);
    // navigator.route("Home", "Club");
    // navigator.route("Club", "Work");

    // let navigator = NavigatorFn::new(|from, to| println!("Specific route from {} to {}", from, to));
    // navigator.route("Home", "Club");
    // navigator.route("Club", "Work");

    // -------------------- Composite pattern
    // https://refactoring.guru/design-patterns/composite
    // let file1 = File::new("File 1");
    // let file2 = File::new("File 2");
    // let file3 = File::new("File 3");

    // let mut folder1 = Folder::new("Folder 1");
    // folder1.add(file1);

    // let mut folder2 = Folder::new("Folder 2");
    // folder2.add(file2);
    // folder2.add(file3);
    // folder2.add(folder1);

    // folder2.search("rose");

    // -------------------- Factory pattern
    // https://refactoring.guru/design-patterns/factory-method
    // let dialog = initialize();
    // dialog.render();
    // dialog.refresh();

    // let ordinary_maze = OrdinaryMaze::new();
    // run(ordinary_maze);

    // let magic_maze = MagicMaze::new();
    // run(magic_maze);

    // -------------------- Builder pattern
    // https://refactoring.guru/design-patterns/builder

    // let mut car_builder = CarBuilder::default();
    // Director::construct_sports_car(&mut car_builder);

    // let car: Car = car_builder.build();
    // println!("Car built: {:?}\n", car.car_type());

    // let mut manual_builder = CarManualBuilder::default();
    // Director::construct_city_car(&mut manual_builder);

    // let manual: Manual = manual_builder.build();
    // println!("Car manual built:\n{}", manual);

    // -------------------- Singleton pattern
    // https://refactoring.guru/design-patterns/singleton

    // let mut global_state = 0u32;

    // change(&mut global_state);

    // println!("Final state: {}", global_state);

    // do_a_call();
    // do_a_call();
    // do_a_call();

    // let array = ARRAY.lock().unwrap();
    // println!("Called {} times: {:?}", array.len(), array);
    // drop(array);

    // *ARRAY.lock().unwrap() = vec![3, 4, 5, 6];

    // println!("New singleton object: {:?}", ARRAY.lock().unwrap());
    // let array2 = ARRAY.lock().unwrap();

    // println!("Called {} times: {:?}", array2.len(), array2);

    // -------------------- Observer pattern
    // https://refactoring.guru/design-patterns/observer

    //     let mut editor = Editor::default();

    //     editor.events().subscribe(Event::Load, |file_path| {
    //         let log = "/path/to/log/file.txt".to_string();
    //         println!("Save log to {}: Load file {}", log, file_path);
    //     });

    //     editor.events().subscribe(Event::Save, save_listener);

    //     editor.load("test1.txt".into());
    //     editor.load("test2.txt".into());
    //     editor.save();

    //     editor.events().unsubscribe(Event::Save, save_listener);
    //     editor.save();
    // }

    // fn save_listener(file_path: String) {
    //     let email = "admin@example.com".to_string();
    //     println!("Email to {}: Save file {}", email, file_path);

    // -------------------- Iterator pattern
    // https://refactoring.guru/design-patterns/iterator

    // print!("Iterators are widely used in the standard library: ");
    // let array = &[1, 2, 3];
    // let iterator = array.iter();

    // iterator.for_each(|e| print!("{} ", e));

    // println!("\n\nLet's test our own iterator.\n");

    // let users = UserCollection::new();
    // let mut iterator = users.iter();

    // println!("1nd element: {:?}", iterator.next());
    // println!("2nd element: {:?}", iterator.next());
    // println!("3rd element: {:?}", iterator.next());
    // println!("4th element: {:?}", iterator.next());

    // print!("\nAll elements in user collection: ");
    // users.iter().for_each(|e| print!("{} ", e));

    // println!();

    // -------------------- Adapter pattern
    // https://refactoring.guru/design-patterns/adapter

    // let target = OrdinaryTarget;

    // print!("A compatible target can be directly called: ");
    // call(target);

    // let adaptee = SpecificTarget;

    // println!(
    //     "Adaptee is incompatible with client: '{}'",
    //     adaptee.specific_request()
    // );

    // let adapter = TargetAdapter::new(adaptee);

    // print!("But with adapter client can call its method: ");
    // call(adapter);

    // fn call(target: impl Target) {
    //     println!("'{}'", target.request());
    // }

    // -------------------- Facade pattern
    // https://refactoring.guru/design-patterns/facade

    // let mut wallet = WalletFacade::new("abc".into(), 1234);
    // println!();

    // // Wallet Facade interacts with the account, code, wallet, notification and
    // // ledger behind the scenes.
    // let _ = wallet.add_money_to_wallet(&"abc".into(), 1234, 10);
    // println!();

    // let _ = wallet.deduct_money_from_wallet(&"abc".into(), 1234, 5);
}
