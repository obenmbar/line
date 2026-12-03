pub fn scytale_decoder(s: String, letters_per_turn: usize) -> Option<String> {
      if s.is_empty() || letters_per_turn ==0 {
        return None;
      }
      
    let   res: Vec<char> = s.chars().collect();
    let mut result = String::new();
    for i  in 0..letters_per_turn {
      let mut  j = i ;
      while j < res.len() {
        result.push(res[j]);
        j+=letters_per_turn;
      }
    }
    Some(result) 
}
