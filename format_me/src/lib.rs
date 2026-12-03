use std::fmt;
#[derive(Debug,PartialEq,Eq,Clone)]
pub struct Park {
pub name : Option<String>,
pub park_type : ParkType,
pub address : Option<String>,
pub cap : Option<String>,
pub state : Option<String>,
}
#[derive(Debug,PartialEq,Eq,Clone)]
pub enum ParkType {
Garden,
Forest,
Playground,
}

impl fmt::Display for Park {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          let name = self.name.as_deref().unwrap_or("No name");
          let address = self.address.as_deref().unwrap_or("No address");
          let cap = self.cap.as_deref().unwrap_or("No cap");
          let state = self.state.as_deref().unwrap_or("No state");

    
          write!(f,"{} - {name}, {address}, {cap} - {state}",self.park_type)
    }
}

impl fmt::Display for ParkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let park =  match self {
            ParkType::Garden => "garden",
            ParkType::Forest =>"forest",
                _ =>"playground",
        };
        write!(f,"{}",park)
    }
}
