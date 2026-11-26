pub fn lucas_number(n: u32) -> u32 {
 if  n  == 0 {
    return 2 ;

 }
 if n == 1 {
    return 1;
 }
 let mut a = 2 ;
 let mut  b = 1 ;
 for _ in (1..n) {
   let next  = a+b ;
   a =b;
   b =  next;
 }
 b
}
