// txt2md_converter.rs

use std::{io, path::Path};

use crate::utils::FileToMDConverter;

pub struct CallTxtToMD;

impl FileToMDConverter for CallTxtToMD{
    fn call_converter(target_filename: &str, output_filename: &str) {
       //TODO: test input file ending maybe?
       if let Err(e) = convert_txt_to_md(Path::new(target_filename), Path::new(output_filename)){
           eprintln!("Failed executing txt to md conversion for file: '{target_filename}'! Error: {e}"); 
       }
    }
}

enum InputToken<'a>{
    TextLine(&'a str),
    EmptyLine,
}

impl<'a> From<&'a str> for InputToken<'a>{
    fn from(value: &'a str) -> Self {
        if value.is_empty(){
            return InputToken::EmptyLine;
        }
        InputToken::TextLine(value)
    } 
}

enum OutputToken<'a>{
    Text(&'a str),
    EmptyLine,
    LineBreak,
    Space,
    HashSign,
    SpText(BOString<'a>),
}

#[derive(Clone)]
enum BOString<'a>{
    Owned(String),
    Borrowed(&'a str),
}

impl<'a> From<&'a BOString<'a>> for &'a str{
    fn from(value: &'a BOString<'a>) -> &'a str {
        match value {
           BOString::Borrowed(text) => text,
           BOString::Owned(text) => text,
        }
    }
}

impl<'str : 'ot, 'ot> From<&'ot OutputToken<'str>> for &'ot str {
    fn from(value: &'ot OutputToken) -> &'ot str{
        match value{
            OutputToken::Text(text_str) => text_str,
            OutputToken::LineBreak => "\n",
            OutputToken::Space => " ",
            OutputToken::HashSign => "#",
            OutputToken::EmptyLine => "",
            OutputToken::SpText(text_owned) => text_owned.into(),
        }
    } 
}

impl<'str : 'ot, 'ot> From<&'ot OutputToken<'str>> for BOString<'ot> {
    fn from(value: &'ot OutputToken) -> BOString<'ot>{
        match value{
            OutputToken::Text(text_str) => BOString::Borrowed(text_str),
            OutputToken::LineBreak => BOString::Borrowed("\n"),
            OutputToken::Space => BOString::Borrowed(" "),
            OutputToken::HashSign => BOString::Borrowed("#"),
            OutputToken::EmptyLine => BOString::Borrowed(""),
            OutputToken::SpText(text_owned) => text_owned.to_owned(),
        }
    } 
}

pub fn convert_txt_to_md(input_file_path : &Path, output_file_path : &Path) -> io::Result<()>{
        let txt_file = read_file_into_string_w_encoding_conv(input_file_path)?;
        let lines = txt_file.lines();
        let (low_bound, up_bound) = lines.size_hint();
        let cap = up_bound.unwrap_or(low_bound);
        let mut input_tokens : Vec<InputToken> = Vec::with_capacity(cap); 
        let mut output_tokens : Vec<OutputToken> = Vec::with_capacity(cap); 

        parse_in_txt(&txt_file, &mut input_tokens);
        parse_out_md(&input_tokens, &mut output_tokens);
        create_new_md_file(output_file_path, &output_tokens)?;

        Ok(())
}

fn read_file_into_string_w_encoding_conv(input_file_path : &Path) -> io::Result<String>{
     let txt_file = match std::fs::read_to_string(input_file_path){
            Ok(txt_file) => txt_file,
            Err(e) => {
                let inp_file_str = input_file_path.to_str().unwrap_or("[failed path conv!]");
                eprintln!("Failed to read in file: '{}'! Error: {e}", inp_file_str);
                eprintln!("Trying to read in file: '{}' as UTF-16 LE...", inp_file_str);
                let txt_file_u8 = std::fs::read(input_file_path)?;

                // create u16 iterator from u8 vec
                let iter = (0..&txt_file_u8.len()/2)
                .map(|i| u16::from_le_bytes([txt_file_u8[2*i], txt_file_u8[2*i+1]]));
                // try to create string from u16 iterator
                let txt_file_u16 = std::char::decode_utf16(iter).collect::<Result<String, _>>();
                match txt_file_u16{
                    Err(e) => {
                       // if u16 failed, try to decode u8 vec to string with lossy conversion  
                       eprintln!("Failed conversion to UTF-16 LE of file: '{}'! Error: {e}", inp_file_str);
                       eprintln!("Trying to read in file: '{}' as UTF-8 lossy...", inp_file_str);
                       String::from_utf8_lossy(&txt_file_u8).to_string()
                    },
                    Ok(txt_file) => {
                        txt_file
                    }
                }
            },
        };
     Ok(txt_file)
}

fn parse_in_txt<'a, 'b>(txt_file : &'a str, input_tokens : &'b mut Vec<InputToken<'a>>)
where 'a : 'b {
        txt_file.lines().for_each(|line| {
            input_tokens.push(InputToken::from(line));
        });
}

fn parse_out_md<'a, 'b, 'c>(input_tokens : &'b Vec<InputToken<'a>>, output_tokens : &'c mut Vec<OutputToken<'a>>)
where 
    'a : 'b,
    'a : 'c
{
    let mut empty_line_before = 0;
    let mut empty_line_after = 0;
    let mut text_line_for_hl : Option<usize> = None;

    let mut i = 0;
        while i < input_tokens.len() {
            let inp_tkn = &input_tokens[i];
            match inp_tkn{
                InputToken::TextLine(line_str) => {
                    if let Some(_id) = text_line_for_hl{
                            empty_line_before = empty_line_after;
                            empty_line_after = 0;
                    }
                    if empty_line_before >= 2{
                       text_line_for_hl = Some(output_tokens.len());
                    }
                    output_tokens.push(OutputToken::Text(line_str));
                    output_tokens.push(OutputToken::LineBreak);
                    output_tokens.push(OutputToken::LineBreak);
                },
                InputToken::EmptyLine => {
                    match text_line_for_hl{
                        Some(id) if empty_line_before >= 1 && empty_line_after >= 0 => {
                            output_tokens.insert(id, OutputToken::Space);
                            output_tokens.insert(id, OutputToken::HashSign);
                            output_tokens.insert(id, OutputToken::HashSign);
                            output_tokens.insert(id, OutputToken::HashSign);
                            text_line_for_hl.take();
                            empty_line_before = empty_line_after;
                            empty_line_after = 0;
                        },
                        Some(_id) => {
                            empty_line_after += 1;
                        },
                        None => {
                            empty_line_before += 1;
                        },
                    }
 
                    output_tokens.push(OutputToken::EmptyLine);
                    output_tokens.push(OutputToken::LineBreak);
                    output_tokens.push(OutputToken::LineBreak);
                },
            }
            i += 1;
        }
}

fn create_new_md_file<'a, 'b>(output_file_path : &Path, output_tokens : &'b Vec<OutputToken<'a>>) -> io::Result<()>
where 'a : 'b
{
    let mut md_file = String::new();
    for tk in output_tokens.iter(){
        md_file.push_str(tk.into());
    }
    std::fs::write(output_file_path, &md_file)?;
    Ok(())
}

