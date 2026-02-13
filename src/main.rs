use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"] // Conecta al archivo de gramática
pub struct MyLexer;

fn main() {
    // Código de ejemplo que Lexer va a analizar
    let input = "let mut x = 10 + 5; let y = 100;";

    println!("--- ANALIZADOR LÉXICO PARA L ---");

    match MyLexer::parse(Rule::file, input) {
        Ok(pairs) => {
            for pair in pairs {
                for inner in pair.into_inner() {
                    if inner.as_rule() == Rule::statement {
                        println!("\nSentencia encontrada: {}", inner.as_str());
                        for token in inner.into_inner() {
                            println!("  -> Token: {:?} | Valor: '{}'", token.as_rule(), token.as_str());
                        }
                    }
                }
            }
        },
        Err(e) => println!("Error de sintaxis: {}", e),
    }
}