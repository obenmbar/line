pub fn matrix_determinant(matrix: [[isize; 3]; 3]) -> isize {
     let [[a,b,c],
          [d,e,f],
          [g,h,i]] =  matrix;

          a*((e*i)-(f*h)) - b *((d*i)-(g*f)) + c * ((d*h) - (e*g))
     

}