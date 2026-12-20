pub fn tokenize_wowdb_text(text: &str) -> Vec<&str> {
    let mut tokens: Vec<&str> = Vec::new();
    let words = text.split_whitespace();
    for word in words {
        if word.starts_with('$') {
            //tokens.push(word.trim_left_matches('$'));
            //tokens.push(word);
            categorize_token(word);
        }
    }
    return tokens;
}

pub fn categorize_token(token: &str) {
    match token.as_bytes() {
        [b'$', b'@', rest @ ..] => {
            println!("{}", str::from_utf8(rest).expect(""));
        }
        [b'$', b'<', rest @ .., b'>'] => {
            println!("{}", str::from_utf8(rest).expect(""));
        }
        _ => {
            println!("{token}");
        }
    }
}
