use std::fmt;

#[derive(Debug, Clone)]
pub struct Matrix(pub Vec<Vec<i32>>);

impl Matrix {
    pub fn new(slice: &[&[i32]]) -> Self {
         let row =  slice.iter().map(|sl| sl.to_vec()).collect::<Vec<_>>();
         Self(row)
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i,row) in self.0.enumerate() {

            let line =  row.iter().map(|val| val.to_string()).collect::<Vec<_>>().join(" ")
          if i  == 0 {
            write!(f,"({})",line)?
          }else {
            write
          }


        }
    }
}
