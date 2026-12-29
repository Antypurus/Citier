use std::{collections::HashSet, hash::Hash, ops::Range};

#[derive(Debug)]
enum SpellEmbedType {
    Name,
    Description,
    Aura,
}

#[derive(Debug)]
enum SpellTextPlaceholderKind<'a> {
    Value(String),
    SpellEmbed { spell_id: u64, embed_type: SpellEmbedType },
    Variable { variable_name: &'a str },
    Expression(String),
    Conditional(String),
    ScaledValue { factor: f64, op: String, reference: String },
    Grammar { first: String, second: String, grammar_type: String },
    None,
}

#[derive(Debug)]
pub struct SpellTextPlaceholder<'a> {
    pub range: Range<usize>,
    pub kind: SpellTextPlaceholderKind<'a>,
}

pub fn GatherTooltipSpellTextPlaceholders(text: &str) -> Vec<SpellTextPlaceholder> {
    let mut tokens: Vec<SpellTextPlaceholder> = Vec::new();

    for word in text.split_whitespace() {
        if word.starts_with('$') {
            let kind = CategorizeSpellTextPlaceholder(word);

            let tokenStartIndex = (word.as_ptr() as usize) - (text.as_ptr() as usize);
            let tokenEndIndex = tokenStartIndex + word.len();

            tokens.push(SpellTextPlaceholder {
                range: tokenStartIndex..tokenEndIndex,
                kind: kind,
            });
        }
    }

    return tokens;
}

pub fn CategorizeSpellTextPlaceholder(token: &str) -> SpellTextPlaceholderKind {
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

    return SpellTextPlaceholderKind::None;
}

pub fn classify_simple_value_token(token: &str) {
    println!("Token for simple value classification: {}", token);
}
