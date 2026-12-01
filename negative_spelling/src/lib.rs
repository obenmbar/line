pub fn negative_spell(n: i64) -> String {

    if n > 0 {
        return "error: positive number".to_string();
    }
    
     if n==0 {
        return "zero".to_string();
     }

     if n == -1000000 {
      return "minus one million".to_string();
     }

     let res = spell(n.abs());

    "minus ".to_string()+ &res
}

 fn spell(nbr: i64) -> String {
 let ones = vec!["","one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen"];
      let twen = vec!["", "","twenty","thirty","forty","fifty","sixty","seventy","eighty","ninety"];
    
  
  let res =   match nbr {
        (1..=19) => ones[nbr as usize].to_string(),
        (20..=99) =>  {
            let t = nbr/10;
            let o =  nbr%10;
       if o ==0 {
        twen[t as usize].to_string()
       }else {
        format!("{}-{}",twen[t as usize],ones[o as usize])
       }
        },
        (100..=999) => {
            let t = nbr/100;
            let o = spell(nbr%100);
            if o.is_empty() {
                format!("{} hundred",ones[t as usize])
            }else {
                format!("{} hundred {}",ones[t as usize],o)
            }
        },
        (1000..=999999) => {
              let t = nbr/1000;
            let o = spell(nbr%1000);
            if o.is_empty(){
                format!("{} thousand",spell(t))
            }else {
                format!("{} thousand {}",spell(t),o)
            }
        },
  
        _ => "".to_string(),
          
    };
 res
 }