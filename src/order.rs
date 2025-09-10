#[derive(Debug)]
 pub struct Computer {
    cpu: String,
    memory: u32,
    storage: u32,
}
#[derive(Debug)]
pub enum OrderStatus {
    Pending,
    Shipped,
    Delivered,
    Cancelled,
}


impl Computer {
   pub fn new(cpu:String, memory:u32, storage:u32) -> Self {
      Self{cpu,memory,storage}
    }
    pub fn upgrade_memory(&mut self, new_memory:u32)-> &mut Self{
        self.memory=new_memory;
        self
    }
    pub  fn upgrade_cpu(&mut self, new_cpu:String)-> &mut Self{
        self.cpu=new_cpu;
        self
    }
}


impl OrderStatus{
   pub fn check_status(&self){
        match self{
            OrderStatus::Pending => {
                println!("Your order is pending.");
            },
            OrderStatus::Shipped => {
                println!("Your order has been shipped.");
            },
           other_status=>{
            println!("your order has been {other_status:?}.");
           }
        }
    }
}