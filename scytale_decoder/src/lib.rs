pub fn scytale_decoder(s: String, letters_per_turn: usize) -> Option<String> {
    if s.is_empty() || letters_per_turn == 0 {
        return None;
    }

     let res : Vec::<char> = s.chars().collect();  
     let mut result = String::new();
   
     for start in 0..letters_per_turn {
         let mut i = start;
     while  i < res.len() {

       result.push(res[i]);
       i += letters_per_turn;
     }
     }
     Some(result)
}
