use std::io::{Read, Seek};

use byteorder::{BigEndian, LittleEndian, NativeEndian, NetworkEndian, ReadBytesExt};
use lexopt::{Arg, Parser, ValueExt};
struct Args {
    format: String,
    filename: String,
    start: Option<u64>,
    end: Option<u64>,
    count: Option<u64>
}

fn parse_args() -> Result<Args, lexopt::Error> {
    let mut format = None;
    let mut filename = None;
    let mut start: Option<u64> = None;
    let mut end: Option<u64> = None;
    let mut count = None;

    let mut parser = Parser::from_env();
    while let Some(arg) = parser.next()? {
        match arg {
            Arg::Value(val) => {
                if format.is_none() {
                    format = Some(val.string()?);
                } else if filename.is_none() {
                    filename = Some(val.string()?);
                } else {
                    return Err(lexopt::Error::UnexpectedArgument(val.into()));
                }
            }
            Arg::Long("start") => {
                let val_str = parser.value()?.string()?;
                start = Some(
                    if val_str.starts_with("0x") {
                        u64::from_str_radix(&val_str[2..], 16)
                    } else {
                        val_str.parse()
                    }
                    .map_err(|e| lexopt::Error::ParsingFailed {
                        value: val_str.clone(),
                        error: Box::new(e),
                    })?,
                );
            }
            Arg::Long("end") => {
                let val_str = parser.value()?.string()?;
                end = Some(
                    if val_str.starts_with("0x") {
                        u64::from_str_radix(&val_str[2..], 16)
                    } else {
                        val_str.parse()
                    }
                    .map_err(|e| lexopt::Error::ParsingFailed {
                        value: val_str.clone(),
                        error: Box::new(e),
                    })?,
                );
            }
            Arg::Long("count") => {
                let val_str = parser.value()?.string()?;
                count = Some(
                    if val_str.starts_with("0x") {
                        u64::from_str_radix(&val_str[2..], 16)
                    } else {
                        val_str.parse()
                    }
                    .map_err(|e| lexopt::Error::ParsingFailed {
                        value: val_str.clone(),
                        error: Box::new(e),
                    })?,
                );
            }
            Arg::Long("help") => {
                println!(
                    "Usage: struct-unpack [--start <offset>]  [--end <offset>] <format> <filename>"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }

    Ok(Args {
        format: format.expect("No format specified"),
        filename: filename.expect("No filename specified"),
        start: start,
        end,
        count,
    })
}

enum ParseItem {
    NativeEndian,
    LittleEndian,
    BigEndian,
    NetworkEndian,
    Pad(u64),
    Char(u64),
    Sbyte(u64),
    Byte(u64),
    Bool(u64),
    Short(u64),
    UShort(u64),
    Int(u64),
    UInt(u64),
    Long(u64),
    ULong(u64),
    LongLong(u64),
    ULongLong(u64),
    Float(u64),
    Double(u64),
    CharArray(u64),
    PascalString(u64),
    Pointer(u64),
}

enum Endianness {
    Native,
    Little,
    Big,
    Network,
}

fn main() -> Result<(), std::io::Error> {
    let args = parse_args().expect("Failed to parse command line");

    let mut items = std::collections::LinkedList::new();
    let mut repeat_count = None;
    for c in args.format.chars() {
        match c {
            '@' => {
                if !items.is_empty() {
                    panic!("Endianess specifier must be at the beginning of the format string");
                }
                items.push_back(ParseItem::NativeEndian)
            } //native size
            '=' => {
                if !items.is_empty() {
                    panic!("Endianess specifier must be at the beginning of the format string");
                }
                items.push_back(ParseItem::NativeEndian)
            } //standard size
            '<' => {
                if !items.is_empty() {
                    panic!("Endianess specifier must be at the beginning of the format string");
                }
                items.push_back(ParseItem::LittleEndian)
            }
            '>' => {
                if !items.is_empty() {
                    panic!("Endianess specifier must be at the beginning of the format string");
                }
                items.push_back(ParseItem::BigEndian)
            }
            '!' => {
                if !items.is_empty() {
                    panic!("Endianess specifier must be at the beginning of the format string");
                }
                items.push_back(ParseItem::NetworkEndian)
            }
            'x' => {
                items.push_back(ParseItem::Pad(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'c' => {
                items.push_back(ParseItem::Char(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'b' => {
                items.push_back(ParseItem::Sbyte(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'B' => {
                items.push_back(ParseItem::Byte(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            '?' => {
                items.push_back(ParseItem::Bool(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'h' => {
                items.push_back(ParseItem::Short(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'H' => {
                items.push_back(ParseItem::UShort(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'i' => {
                items.push_back(ParseItem::Int(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'I' => {
                items.push_back(ParseItem::UInt(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'l' => {
                items.push_back(ParseItem::Long(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'L' => {
                items.push_back(ParseItem::ULong(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'q' => {
                items.push_back(ParseItem::LongLong(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'Q' => {
                items.push_back(ParseItem::ULongLong(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'f' => {
                items.push_back(ParseItem::Float(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'd' => {
                items.push_back(ParseItem::Double(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            's' => {
                items.push_back(ParseItem::CharArray(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'p' => {
                items.push_back(ParseItem::PascalString(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            'P' => {
                items.push_back(ParseItem::Pointer(repeat_count.unwrap_or(1)));
                repeat_count = None;
            }
            '0'..'9' => {
                if let Some(count) = repeat_count {
                    repeat_count = Some(count * 10 + (c as u64 - '0' as u64));
                } else {
                    repeat_count = Some(c as u64 - '0' as u64);
                }
            }
            ' ' | '\t' | '\n' => {} //ignore whitespace
            _ => panic!("Unknown format character: {}", c),
        }
    }

    //lets open the file here and read the data, then we can iterate over the items and unpack the data accordingly
    if let Some(file) = std::fs::File::open(&args.filename).ok() {
        let end = args.end.unwrap_or(file.metadata()?.len());

        let mut reader = std::io::BufReader::new(&file);
        if let Some(start) = args.start {
            reader
                .seek(std::io::SeekFrom::Start(start))
                .expect("Failed to seek to start offset");
        }

        if let Some(first) = items.front() {
            let endianness = match first {
                ParseItem::NativeEndian => {
                    items.pop_front();
                    Endianness::Native
                }
                ParseItem::LittleEndian => {
                    items.pop_front();
                    Endianness::Little
                }
                ParseItem::BigEndian => {
                    items.pop_front();
                    Endianness::Big
                }
                ParseItem::NetworkEndian => {
                    items.pop_front();
                    Endianness::Network
                }
                _ => Endianness::Native,
            };


            println!("typedef struct astruct {{");
            define_struct(&items);
            println!("}} astruct;");
            println!();

            println!("astruct values[] = {{");
            let mut index = 0;
            while reader.stream_position()? < end {
                if let Some(count) = args.count && index >= count{
                    break;
                }
                println!("\t{{ ");
                //println!("Offset: 0x{:08x}", reader.stream_position()?);
                unpack_data(&items, &mut reader, &endianness).expect("Failed to unpack data");
                println!("\t}}, ");
                index += 1;
            }
            println!("}};");
        };
    }
    Ok(())
}

/// A helper macro to read data with the specified endianness given that the endianness is determined at runtime
macro_rules! read_with_endianness {
    ($reader:expr, $buffer:expr, $endianness:expr, $method:ident) => {
        match $endianness {
            Endianness::Little => $reader.$method::<LittleEndian>($buffer),
            Endianness::Big => $reader.$method::<BigEndian>($buffer),
            Endianness::Network => $reader.$method::<NetworkEndian>($buffer),
            Endianness::Native => $reader.$method::<NativeEndian>($buffer),
        }
    };
}

fn define_struct(
    items: &std::collections::LinkedList<ParseItem>,
) {
    //once the file is open, check if the first item is an endianess specifier, if not, assume native endianess,
    //pop it from the items vector and use it as the default endianess for the rest of the items
    let mut field_index = 0;
    for item in items {
        match item {
            ParseItem::Pad(n) => {
                println!("\t\t//padding {} bytes", n);
            }
            ParseItem::Char(n) => {
                match *n {
                    1 => println!("\tchar field_{};", field_index),
                    _ => println!("\tchar field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Sbyte(n) => {
                match *n {
                    1 => println!("\tsigned char field_{};", field_index),
                    _ => println!("\tsigned char field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Byte(n) => {
                match *n {
                    1 => println!("\tunsigned char field_{};", field_index),
                    _ => println!("\tunsigned char field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Bool(_n) => {
                // Handle bool
            }
            ParseItem::Short(n) => {
                match *n {
                    1 => println!("\tshort field_{};", field_index),
                    _ => println!("\tshort field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::UShort(n) => {
                match *n {
                    1 => println!("\tunsigned short field_{};", field_index),
                    _ => println!("\tunsigned short field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Int(n) => {
                match *n {
                    1 => println!("\tint field_{};", field_index),
                    _ => println!("\tint field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::UInt(n) => {
                match *n {
                    1 => println!("\tunsigned int field_{};", field_index),
                    _ => println!("\tunsigned int field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Long(n) => {
                match *n {
                    1 => println!("\tlong field_{};", field_index),
                    _ => println!("\tlong field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::ULong(n) => {
                match *n {
                    1 => println!("\tunsigned long field_{};", field_index),
                    _ => println!("\tunsigned long field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::LongLong(n) => {
                match *n {
                    1 => println!("\tlong long field_{};", field_index),
                    _ => println!("\tlong long field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::ULongLong(n) => {
                match *n {
                    1 => println!("\tunsigned long long field_{};", field_index),
                    _ => println!("\tunsigned long long field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Float(n) => {
                match *n {
                    1 => println!("\tfloat field_{};", field_index),
                    _ => println!("\tfloat field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::Double(n) => {
                match *n {
                    1 => println!("\tdouble field_{};", field_index),
                    _ => println!("\tdouble field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::CharArray(n) => {
                match *n {
                    1 => println!("\tchar field_{};", field_index),
                    _ => println!("\tchar field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            ParseItem::PascalString(_n) => {
                // Handle pascal string
            }
            ParseItem::Pointer(n) => {
                match *n {
                    1 => println!("\tvoid* field_{};", field_index),
                    _ => println!("\tvoid* field_{}[{}];", field_index, n),
                };
                field_index += 1;
            }
            _ => {}
        }
    }
}

fn unpack_data(
    items: &std::collections::LinkedList<ParseItem>,
    reader: &mut dyn Read,
    endianness: &Endianness,
) -> Result<(), std::io::Error> {
    //once the file is open, check if the first item is an endianess specifier, if not, assume native endianess,
    //pop it from the items vector and use it as the default endianess for the rest of the items
    for item in items {
        match item {
            ParseItem::Pad(n) => {
                let mut buffer = vec![0; *n as usize];
                reader.read_exact(&mut buffer)?;
            }
            ParseItem::Char(n) => {
                let mut buffer = vec![0; *n as usize];
                reader.read_exact(&mut buffer)?;
                //print this as individual ascii chars, escape non-printable characters
                let chars = buffer
                    .iter()
                    .map(|b| {
                        let escaped = std::ascii::escape_default(*b).collect::<Vec<u8>>();
                        String::from_utf8(escaped).unwrap()
                    })
                    .collect::<Vec<_>>()
                    .join("', '");
                match *n {
                    1 => println!("\t\t'{}',", chars),
                    _ => println!("\t\t{{'{}'}},", chars),
                };
            }
            ParseItem::Sbyte(n) => {
                let mut buffer = vec![0; *n as usize];
                reader.read_exact(&mut buffer)?;
                //hex encode
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:02x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };
            }
            ParseItem::Byte(n) => {
                let mut buffer = vec![0; *n as usize];
                reader.read_exact(&mut buffer)?;
                //hex encode
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:02x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };
            }
            ParseItem::Bool(_n) => {
                // Handle bool
            }
            ParseItem::Short(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_i16_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:04x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::UShort(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_u16_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:04x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::Int(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_i32_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:08x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::UInt(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_u32_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:08x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::Long(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_i32_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:08x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::ULong(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_u32_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:08x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::LongLong(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_i64_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:016x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::ULongLong(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_u64_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:016x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::Float(n) => {
                let mut buffer: Vec<f32> = vec![0.0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_f32_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("{}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::Double(n) => {
                let mut buffer: Vec<f64> = vec![0.0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_f64_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("{}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };

            }
            ParseItem::CharArray(n) => {
                let mut buffer = vec![0; *n as usize];
                reader.read_exact(&mut buffer)?;
                // let's assume the char array is ascii encoded, we can convert it to a string and print it
                let escaped: Vec<u8> = buffer
                    .iter()
                    .flat_map(|b| std::ascii::escape_default(*b))
                    .collect();
                let str = str::from_utf8(&escaped).expect("Failed to convert char array to string");

                println!("\t\t\"{}\",", str);
            }
            ParseItem::PascalString(_n) => {
                // Handle pascal string
            }
            ParseItem::Pointer(n) => {
                let mut buffer = vec![0; *n as usize];
                read_with_endianness!(reader, &mut buffer, endianness, read_u64_into)?;
                let hex = buffer
                    .iter()
                    .map(|b| format!("0x{:016x}", b))
                    .collect::<Vec<_>>()
                    .join(", ");
                match *n {
                    1 => println!("\t\t{},", hex),
                    _ => println!("\t\t{{{}}},", hex),
                };
            }
            _ => {}
        }
    }
    Ok(())
}
