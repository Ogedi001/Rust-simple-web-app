
//moves to lib.rs
//mod order;

//use order::{Computer,OrderStatus};
use mini_project_1::{Computer,OrderStatus};



fn main() {

    let mut itel_computer= Computer::new(String::from("Intel i7"), 16,512);
   println!("Itel computer before upgrade:{:#?}",itel_computer);
   //upgrade memory and cpu using method chaining
    itel_computer
    .upgrade_cpu(String::from("Intel i9"))
    .upgrade_memory(64);

     println!("Itel computer after upgrade:{:#?}",itel_computer);

     OrderStatus::Pending.check_status();
     OrderStatus::Delivered.check_status();
   
}