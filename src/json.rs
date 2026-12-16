//! JSON mínimo (parser + escape) só com a biblioteca padrão.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn pular_espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.pular_espacos();
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, lit: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("texto JSON sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or("escape \\u incompleto")?;
                            let hex = std::str::from_utf8(hex).map_err(|_| "escape \\u inválido")?;
                            let codigo =
                                u32::from_str_radix(hex, 16).map_err(|_| "escape \\u inválido")?;
                            self.pos += 4;
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido em texto JSON".to_string()),
                    }
                }
                _ => {
                    // Recompõe o caractere UTF-8 inteiro a partir do byte inicial.
                    let inicio = self.pos - 1;
                    let mut fim = self.pos;
                    while fim < self.bytes.len() && (self.bytes[fim] & 0xC0) == 0x80 {
                        fim += 1;
                    }
                    let trecho = std::str::from_utf8(&self.bytes[inicio..fim])
                        .map_err(|_| "UTF-8 inválido em texto JSON")?;
                    out.push_str(trecho);
                    self.pos = fim;
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido")?;
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = self.texto()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperava ',' ou '}}' na posição {}", self.pos)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperava ',' ou ']' na posição {}", self.pos)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        bytes: entrada.as_bytes(),
        pos: 0,
    };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn analisa_objeto_aninhado() {
        let v = analisar(r#"{"a":[1,2.5,"três"],"b":true,"c":null}"#).unwrap();
        assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 3);
        assert_eq!(v.get("b"), Some(&Valor::Bool(true)));
    }

    #[test]
    fn rejeita_lixo() {
        assert!(analisar("{} resto").is_err());
        assert!(analisar("{").is_err());
    }

    #[test]
    fn escapa_aspas_e_controles() {
        assert_eq!(escapar("a\"b\nc"), "a\\\"b\\nc");
    }
}
