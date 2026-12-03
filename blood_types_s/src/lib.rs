#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}
 use crate::Antigen::*;
 use crate::RhFactor::*;
impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
         let rh_ok = match (self.rh_factor,other.rh_factor) {
            (RhFactor::Negative,RhFactor::Positive) => false ,
             _=> true ,
         };
         let antigen_ok = match (self.antigen,other.antigen) {
             (AB,_) => true ,
             (A,A|O) => true,
             (B,B|O) => true ,
             (O,O) => true ,
             (_,_) => false
         };

         rh_ok && antigen_ok
    }
     fn vec() -> Vec<Self> {
        let res =  vec![
        Self{antigen:A,rh_factor:Positive},
        Self{antigen:A,rh_factor:Negative},
        Self{antigen:AB,rh_factor:Positive},
        Self{antigen:AB,rh_factor:Negative},
        Self{antigen:B,rh_factor:Positive},
        Self{antigen:B,rh_factor:Negative},
        Self{antigen:O,rh_factor:Positive},
        Self{antigen:O,rh_factor:Negative}];
        res

     }
    pub fn donors(self) -> Vec<Self> {
        let mut res = Self::vec();
        res.retain(|other| self.can_receive_from(*other));
        res
    }

    pub fn recipients(self) -> Vec<Self> {
             let mut res = Self::vec();
        res.retain(|&other| other.can_receive_from(self));
        res
    }
}
