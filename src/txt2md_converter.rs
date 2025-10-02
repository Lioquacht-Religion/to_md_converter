// txt2md_converter.rs

use std::{io, path::Path};

use crate::utils::FileToMDConverter;

pub struct CallTxtToMD;

impl FileToMDConverter for CallTxtToMD {
    fn call_converter(target_filename: &str, output_filename: &str) {
        //TODO: test input file ending maybe?
        if let Err(e) = convert_txt_to_md(Path::new(target_filename), Path::new(output_filename)) {
            eprintln!(
                "Failed executing txt to md conversion for file: '{target_filename}'! Error: {e}"
            );
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum SpecialMDChar {
    BackSlash,
    Backtick,
    Astericks,
    Underscore,
    CurlyBrOpen,
    CurlyBrClose,
    SquareBrOpen,
    SquareBrClose,
    RoundBrOpen,
    RoundBrClose,
    HashSign,
    PlusSign,
    MinusSign,
    Dot,
    ExclamationMark,
    BeginningTab,
}

enum TextOrSpToken<'a> {
    Token(SpecialMDChar),
    Text(&'a str),
}

enum InputToken<'a> {
    Textline(&'a str),
    Codeline(&'a str),
    EscapedTextline(Vec<TextOrSpToken<'a>>),
    Emptyline,
}

impl From<&SpecialMDChar> for &str {
    fn from(value: &SpecialMDChar) -> Self {
        match value {
            SpecialMDChar::BackSlash => "\\",
            SpecialMDChar::Backtick => "`",
            SpecialMDChar::Astericks => "*",
            SpecialMDChar::Underscore => "_",
            SpecialMDChar::CurlyBrOpen => "{",
            SpecialMDChar::CurlyBrClose => "}",
            SpecialMDChar::SquareBrOpen => "[",
            SpecialMDChar::SquareBrClose => "]",
            SpecialMDChar::RoundBrOpen => "(",
            SpecialMDChar::RoundBrClose => ")",
            SpecialMDChar::HashSign => "#",
            SpecialMDChar::PlusSign => "+",
            SpecialMDChar::MinusSign => "-",
            SpecialMDChar::Dot => ".",
            SpecialMDChar::ExclamationMark => "!",
            SpecialMDChar::BeginningTab => "\t",
        }
    }
}

impl<'a> From<&'a str> for InputToken<'a> {
    fn from(value: &'a str) -> Self {
        find_special_md_chars_in_txt(value)
    }
}

fn find_special_md_chars_in_txt<'a>(text_line: &'a str) -> InputToken<'a> {
    if text_line.is_empty() {
        return InputToken::Emptyline;
    }
    let mut input_token = InputToken::Textline(text_line);
    let mut text_start_ind: Option<usize> = None;
    for (i, c) in text_line.char_indices() {
        let token = match c {
            '\\' => Some(SpecialMDChar::BackSlash),
            '`' => Some(SpecialMDChar::Backtick),
            '*' => Some(SpecialMDChar::Astericks),
            '_' => Some(SpecialMDChar::Underscore),
            '{' => Some(SpecialMDChar::CurlyBrOpen),
            '}' => Some(SpecialMDChar::CurlyBrClose),
            '[' => Some(SpecialMDChar::SquareBrOpen),
            ']' => Some(SpecialMDChar::SquareBrClose),
            '(' => Some(SpecialMDChar::RoundBrOpen),
            ')' => Some(SpecialMDChar::RoundBrClose),
            '#' => Some(SpecialMDChar::HashSign),
            '+' => Some(SpecialMDChar::PlusSign),
            '-' => Some(SpecialMDChar::MinusSign),
            '.' => Some(SpecialMDChar::Dot),
            '!' => Some(SpecialMDChar::ExclamationMark),
            '\t' => Some(SpecialMDChar::BeginningTab),
            _ => None,
        };

        match token {
            Some(SpecialMDChar::BeginningTab) if i == 0 => {
                if text_line.len() > 1 {
                    input_token = InputToken::Codeline(&text_line[1..]);
                } else {
                    input_token = InputToken::Codeline("");
                }
                break;
            }
            Some(special_char) => match input_token {
                InputToken::Textline(_t) => {
                    let mut tokens = Vec::new();
                    if let Some(start_ind) = text_start_ind {
                        tokens.push(TextOrSpToken::Text(&text_line[start_ind..i]));
                        text_start_ind = None;
                    }
                    tokens.push(TextOrSpToken::Token(special_char));
                    input_token = InputToken::EscapedTextline(tokens);
                }
                InputToken::EscapedTextline(ref mut tokens) => {
                    if let Some(start_ind) = text_start_ind {
                        tokens.push(TextOrSpToken::Text(&text_line[start_ind..i]));
                        text_start_ind = None;
                    }
                    tokens.push(TextOrSpToken::Token(special_char));
                }
                _ => {}
            },
            None => {
                if let None = text_start_ind {
                    text_start_ind = Some(i);
                }
            }
        }
    }
    if let (InputToken::EscapedTextline(ref mut escaped_tokens), Some(start_ind)) =
        (&mut input_token, text_start_ind)
    {
        escaped_tokens.push(TextOrSpToken::Text(&text_line[start_ind..]));
    }
    input_token
}

enum OutputToken<'a> {
    Text(&'a str),
    EmptyLine,
    LineBreak,
    Space,
    SpecialChar(SpecialMDChar),
    Escape,
    SpText(BOString<'a>),
}

#[derive(Clone)]
enum BOString<'a> {
    Owned(String),
    Borrowed(&'a str),
}

impl<'a> From<&'a BOString<'a>> for &'a str {
    fn from(value: &'a BOString<'a>) -> &'a str {
        match value {
            BOString::Borrowed(text) => text,
            BOString::Owned(text) => text,
        }
    }
}

impl<'str: 'ot, 'ot> From<&'ot OutputToken<'str>> for &'ot str {
    fn from(value: &'ot OutputToken) -> &'ot str {
        match value {
            OutputToken::Text(text_str) => text_str,
            OutputToken::LineBreak => "\n",
            OutputToken::Space => " ",
            OutputToken::SpecialChar(spc) => spc.into(),
            OutputToken::EmptyLine => "",
            OutputToken::Escape => "\\",
            OutputToken::SpText(text_owned) => text_owned.into(),
        }
    }
}

impl<'str: 'ot, 'ot> From<&'ot OutputToken<'str>> for BOString<'ot> {
    fn from(value: &'ot OutputToken) -> BOString<'ot> {
        match value {
            OutputToken::Text(text_str) => BOString::Borrowed(text_str),
            OutputToken::LineBreak => BOString::Borrowed("\n"),
            OutputToken::Space => BOString::Borrowed(" "),
            OutputToken::SpecialChar(spc) => BOString::Borrowed(spc.into()),
            OutputToken::EmptyLine => BOString::Borrowed(""),
            OutputToken::Escape => BOString::Borrowed("\\"),
            OutputToken::SpText(text_owned) => text_owned.to_owned(),
        }
    }
}

pub fn convert_txt_to_md(input_file_path: &Path, output_file_path: &Path) -> io::Result<()> {
    let txt_file = read_file_into_string_w_encoding_conv(input_file_path)?;
    let lines = txt_file.lines();
    let (low_bound, up_bound) = lines.size_hint();
    let cap = up_bound.unwrap_or(low_bound);
    let mut input_tokens: Vec<InputToken> = Vec::with_capacity(cap);
    let mut output_tokens: Vec<Vec<OutputToken>> = Vec::with_capacity(cap);

    parse_in_txt(&txt_file, &mut input_tokens);
    parse_out_md(&input_tokens, &mut output_tokens);
    create_new_md_file(output_file_path, &output_tokens)?;

    Ok(())
}

fn read_file_into_string_w_encoding_conv(input_file_path: &Path) -> io::Result<String> {
    let txt_file = match std::fs::read_to_string(input_file_path) {
        Ok(txt_file) => txt_file,
        Err(e) => {
            let inp_file_str = input_file_path.to_str().unwrap_or("[failed path conv!]");
            eprintln!("Failed to read in file: '{}'! Error: {e}", inp_file_str);
            eprintln!("Trying to read in file: '{}' as UTF-16 LE...", inp_file_str);
            let txt_file_u8 = std::fs::read(input_file_path)?;

            // create u16 iterator from u8 vec
            let iter = (0..&txt_file_u8.len() / 2)
                .map(|i| u16::from_le_bytes([txt_file_u8[2 * i], txt_file_u8[2 * i + 1]]));
            // try to create string from u16 iterator
            let txt_file_u16 = std::char::decode_utf16(iter).collect::<Result<String, _>>();
            match txt_file_u16 {
                Err(e) => {
                    // if u16 failed, try to decode u8 vec to string with lossy conversion
                    eprintln!(
                        "Failed conversion to UTF-16 LE of file: '{}'! Error: {e}",
                        inp_file_str
                    );
                    eprintln!(
                        "Trying to read in file: '{}' as UTF-8 lossy...",
                        inp_file_str
                    );
                    String::from_utf8_lossy(&txt_file_u8).to_string()
                }
                Ok(txt_file) => txt_file,
            }
        }
    };
    Ok(txt_file)
}

fn parse_in_txt<'a, 'b>(txt_file: &'a str, input_tokens: &'b mut Vec<InputToken<'a>>)
where
    'a: 'b,
{
    txt_file.lines().for_each(|line| {
        input_tokens.push(InputToken::from(line));
    });
}

fn parse_out_md<'a, 'b, 'c>(
    input_tokens: &'b Vec<InputToken<'a>>,
    output_tokens: &'c mut Vec<Vec<OutputToken<'a>>>,
) where
    'a: 'b,
    'a: 'c,
{
    let mut empty_line_before = 0;
    let mut empty_line_after = 0;
    let mut text_line_for_hl: Option<usize> = None;

    let mut i = 0;
    while i < input_tokens.len() {
        let inp_tkn = &input_tokens[i];
        match inp_tkn {
            InputToken::Codeline(code_line_str) => {
                let mut token_line = Vec::new();
                token_line.push(OutputToken::SpecialChar(SpecialMDChar::BeginningTab));
                token_line.push(OutputToken::Text(code_line_str));
                 handle_text_line(
                    &mut token_line,
                    output_tokens.len(),
                    &mut text_line_for_hl,
                    &mut empty_line_before,
                    &mut empty_line_after,
                );
                output_tokens.push(token_line);
            }
            InputToken::Textline(line_str) => {
                let mut token_line = Vec::new();
                token_line.push(OutputToken::Text(line_str));
                handle_text_line(
                    &mut token_line,
                    output_tokens.len(),
                    &mut text_line_for_hl,
                    &mut empty_line_before,
                    &mut empty_line_after,
                );
                output_tokens.push(token_line);
            }
            InputToken::EscapedTextline(escaped_tokens) => {
                let mut token_line = Vec::new();
                for t in escaped_tokens.iter() {
                    match t {
                        TextOrSpToken::Token(spc) => {
                            token_line.push(OutputToken::Escape);
                            token_line.push(OutputToken::SpecialChar(*spc));
                        }
                        TextOrSpToken::Text(text) => {
                            token_line.push(OutputToken::Text(text));
                        }
                    }
                }

                handle_text_line(
                    &mut token_line,
                    output_tokens.len(),
                    &mut text_line_for_hl,
                    &mut empty_line_before,
                    &mut empty_line_after,
                );
                output_tokens.push(token_line);
            }
            InputToken::Emptyline => {
                let mut token_line = Vec::new();
                match text_line_for_hl {
                    Some(id) if empty_line_before >= 1 
                        //TODO: check this: && empty_line_after >= 0 
                    => {
                        let hl_token_line = &mut output_tokens[id];
                        hl_token_line.insert(0, OutputToken::Space);
                        hl_token_line.insert(0, OutputToken::SpecialChar(SpecialMDChar::HashSign));
                        hl_token_line.insert(0, OutputToken::SpecialChar(SpecialMDChar::HashSign));
                        hl_token_line.insert(0, OutputToken::SpecialChar(SpecialMDChar::HashSign));
                        text_line_for_hl.take();
                        empty_line_before = empty_line_after;
                        empty_line_after = 0;
                    }
                    Some(_id) => {
                        empty_line_after += 1;
                    }
                    None => {
                        empty_line_before += 1;
                    }
                }

                token_line.push(OutputToken::EmptyLine);
                token_line.push(OutputToken::LineBreak);
                token_line.push(OutputToken::LineBreak);
                output_tokens.push(token_line);
            }
        }
        i += 1;
    }
}

fn handle_text_line<'a, 'b, 'c>(
    output_line_tokens: &'b mut Vec<OutputToken<'a>>,
    output_tokens_len: usize,
    text_line_for_hl: &'c mut Option<usize>,
    empty_line_before: &'c mut usize,
    empty_line_after: &'c mut usize,
) {
    if let Some(_id) = text_line_for_hl {
        *empty_line_before = *empty_line_after;
        *empty_line_after = 0;
    }
    if *empty_line_before >= 2 {
        *text_line_for_hl = Some(output_tokens_len);
    }
    output_line_tokens.push(OutputToken::LineBreak);
    output_line_tokens.push(OutputToken::LineBreak);
}

fn create_new_md_file<'a, 'b>(
    output_file_path: &Path,
    output_tokens: &'b Vec<Vec<OutputToken<'a>>>,
) -> io::Result<()>
where
    'a: 'b,
{
    let mut md_file = String::new();
    for token_line in output_tokens.iter() {
        for token in token_line.iter() {
            md_file.push_str(token.into());
        }
    }
    std::fs::write(output_file_path, &md_file)?;
    Ok(())
}
