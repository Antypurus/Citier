use std::{collections::HashSet, hash::Hash};

enum SpellEmbedType {
    Name,
    Description,
    Aura,
}

enum TokenType {
    Value(String),
    SpellEmbed { spell_id: u64, embed_type: SpellEmbedType },
    Variable(String),
    Expression(String),
    Conditional(String),
    ScaledValue { factor: f64, op: String, reference: String },
    Grammar { first: String, second: String, grammar_type: String },
}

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
        //spell embed
        [b'$', b'@', rest @ ..] => {
            println!("spell_embed:{}", str::from_utf8(rest).expect(""));
        }
        //named variable $<variable_name>
        [b'$', b'<', variable_name @ .., b'>'] => {
            println!("named_variable:{}", str::from_utf8(variable_name).expect(""));
        }
        //expression
        [b'$', b'{', expr @ .., b'}'] => {
            println!("Expression:{}", str::from_utf8(expr).expect(""));
        }
        //conditional braching
        [b'$', b'?', condition @ ..] => {
            println!("Conditional: {}", str::from_utf8(condition).expect(""));
        }
        //scaled
        [b'$', scale_op @ (b'/' | b'*'), rest @ ..] => {
            println!("Op: {} Scale: {}", scale_op, str::from_utf8(rest).expect(""));
        }
        //grammar
        [b'$', grammar_type @ (b'l' | b'L' | b'g' | b'G'), rest @ ..] => {
            println!("Grammar Type: {} Scale: {}", grammar_type, str::from_utf8(rest).expect(""));
        }
        //simple value
        _ => {
            println!("Simple Value: {}", token);
            classify_simple_value_token(&token[1..]);
        }
    }
}

pub fn classify_simple_value_token(token: &str) {
    println!("Token for simple value classification: {}", token);
}
