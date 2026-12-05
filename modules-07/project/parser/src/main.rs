mod lexer;
fn help() {
    println!("usage: parser\n");
}

fn main() {
    println!("hello, this is main() from parser");
    let y = parser::add(3, 4);
    println!("y: {y}");

    lexer::lex_me_this("fn main() { \n\tprintln!(\"Hello, World!!!\");\n}\n");
}
