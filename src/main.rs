use std::fs;
use std::io::Read;
use std::io::stdin;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("invalid args");
        std::process::exit(1);
    }

    let mut pc = 0;
    let mut mem: [u8; 30000] = [0; 30000];
    let source: Vec<char> = fs::read_to_string(args[1].as_str())?.chars().collect();

    let mut st: Vec<usize> = Vec::new();

    let mut i: usize = 0;
    while i < source.len() {
        let c = source[i];
        match c {
            '>' => {
                pc += 1;
                i += 1;
            }
            '<' => {
                pc -= 1;
                i += 1;
            }
            '+' => {
                mem[pc] = mem[pc].wrapping_add(1);
                i += 1;
            }
            '-' => {
                mem[pc] = mem[pc].wrapping_sub(1);
                i += 1;
            }
            '.' => {
                print!("{}", mem[pc] as char);
                i += 1
            }
            ',' => {
                if let Some(res) = stdin().bytes().next() {
                    let byte = res?;
                    mem[pc] = byte;
                    i += 1;
                } else {
                    println!("error");
                }
            }
            '[' => {
                if mem[pc] == 0 {
                    let mut depth = 1;
                    i += 1;
                    while depth > 0 && i < source.len() {
                        match source[i] {
                            '[' => depth += 1,
                            ']' => depth -= 1,
                            _ => {}
                        }
                        i += 1;
                    }
                } else {
                    st.push(i);
                    i += 1;
                }
            }

            ']' => {
                if mem[pc] != 0 {
                    if let Some(&start) = st.last() {
                        i = start + 1;
                    } else {
                        println!("expected [ before ]");
                        std::process::exit(1);
                    }
                } else {
                    st.pop();
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    Ok(())
}
