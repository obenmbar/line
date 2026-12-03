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

    format!("minus {}",res)
}

 fn spell( nbr: i64) -> String {
 let ones = vec!["","one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen"];
      let twen = vec!["", "","twenty","thirty","forty","fifty","sixty","seventy","eighty","ninety"];
    

 
       let res = match nbr {
                 (1..=19)  => ones[nbr as usize].to_string(),
        (20..=99)       =>   format!("{}-{}",twen[(nbr/10) as usize],spell(nbr%10)).trim_end_matches('-').to_string(),
        (100..=999)     => format!("{} hundred {}",ones[(nbr/100) as usize],spell(nbr%100)).trim_end().to_string(),
        (1000..=999999) => format!("{} thousand {}",spell(nbr/1000),spell(nbr%1000)).trim_end().to_string(),
                      _ => String::new(),
       };
       res
 }