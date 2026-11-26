pub fn count_factorial_steps(factorial: u64) -> u64 {
     if factorial == 0 ||  factorial == 1 {
        return 0;
     }

     let mut steps: u64 = 1;
     let mut prod: u64  = 1 ;
     while prod < factorial {
        steps+=1;
        match prod.checked_mul(steps) {
            Some(val) => prod = val,
            None => return 0 ,
        }
       

     }
if prod == factorial {
         return steps;
     }
     return 0;
}
