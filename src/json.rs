//! Minimal flat-object JSON parser (numbers, strings, booleans). No crates.

#[derive(Debug, Clone)]
pub enum Value {
    Num(f64),
    Str(String),
    Bool(bool),
}

pub type Req = Vec<(String, Value)>;

pub fn parse(raw: &str) -> Result<Req, String> {
    let b: Vec<char> = raw.chars().collect();
    let mut i = 0usize;
    let mut out: Req = Vec::new();
    let skip = |i: &mut usize| {
        while *i < b.len() && b[*i].is_whitespace() {
            *i += 1;
        }
    };
    skip(&mut i);
    if i >= b.len() || b[i] != '{' {
        return Err("expected JSON object".into());
    }
    i += 1;
    loop {
        skip(&mut i);
        if i < b.len() && b[i] == '}' {
            break;
        }
        if i >= b.len() || b[i] != '"' {
            return Err("expected key".into());
        }
        let key = parse_string(&b, &mut i)?;
        skip(&mut i);
        if i >= b.len() || b[i] != ':' {
            return Err("expected ':'".into());
        }
        i += 1;
        skip(&mut i);
        let val = if i < b.len() && b[i] == '"' {
            Value::Str(parse_string(&b, &mut i)?)
        } else if raw[i..].starts_with("true") {
            i += 4;
            Value::Bool(true)
        } else if raw[i..].starts_with("false") {
            i += 5;
            Value::Bool(false)
        } else {
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || "-+.eE".contains(b[i])) {
                i += 1;
            }
            let s: String = b[start..i].iter().collect();
            Value::Num(s.parse::<f64>().map_err(|_| format!("bad number {}", s))?)
        };
        out.push((key, val));
        skip(&mut i);
        if i < b.len() && b[i] == ',' {
            i += 1;
        } else if i < b.len() && b[i] == '}' {
            break;
        } else {
            return Err("expected ',' or '}'".into());
        }
    }
    Ok(out)
}

fn parse_string(b: &[char], i: &mut usize) -> Result<String, String> {
    *i += 1;
    let mut s = String::new();
    while *i < b.len() {
        match b[*i] {
            '"' => {
                *i += 1;
                return Ok(s);
            }
            '\\' => {
                *i += 1;
                if *i < b.len() {
                    s.push(match b[*i] {
                        'n' => '\n',
                        't' => '\t',
                        other => other,
                    });
                    *i += 1;
                }
            }
            c => {
                s.push(c);
                *i += 1;
            }
        }
    }
    Err("unterminated string".into())
}

pub fn num(req: &Req, key: &str) -> Result<f64, String> {
    for (k, v) in req {
        if k == key {
            if let Value::Num(x) = v {
                return Ok(*x);
            }
            return Err(format!("{} must be a number", key));
        }
    }
    Err(format!("missing {}", key))
}

pub fn txt(req: &Req, key: &str) -> Result<String, String> {
    for (k, v) in req {
        if k == key {
            if let Value::Str(s) = v {
                return Ok(s.clone());
            }
            return Err(format!("{} must be a string", key));
        }
    }
    Err(format!("missing {}", key))
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
