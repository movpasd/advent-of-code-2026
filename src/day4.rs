pub fn part1() {
    let barcodes = read_barcodes();
    let mut instruction_count = 0;
    for barcode in barcodes {
        let barcode_instruction_length = calc_instruction_length(&barcode);
        // println!("{:?} -> {:?}", barcode, barcode_instruction_length);
        instruction_count += barcode_instruction_length;
    }
    println!("{:?}", instruction_count);
}

pub fn part2() {
    let barcodes = read_barcodes();
    let long_barcode: Vec<_> = barcodes.into_iter().flatten().collect();
    let barcode_instruction_length = calc_instruction_length(&long_barcode);
    println!("{:?}", barcode_instruction_length);
}

fn calc_instruction_length(barcode: &[i64]) -> i64 {
    // approach: try each possible length of instruction. split the barcode into classes
    // indexed by class_offset, class_offset + class_index * instruction_length for all
    // valid values of class_index. an instruction of instruction_length exists for this
    // barcode if and only if each class is internally compatible, that is, they're all
    // the same colour or question mark.
    let barcode_length = barcode.len();
    'instruction_lengths: for instruction_length in 1..=(barcode_length - 1) {
        let class_size = barcode_length.div_ceil(instruction_length);
        for class_offset in 0..instruction_length {
            // use -1 as "empty" value
            let mut class_colour = -1;
            for class_index in 0..class_size {
                let this_colour = barcode
                    .get(class_offset + class_index * instruction_length)
                    .copied()
                    // use a question mark as default; calculating for e.g. `ryryr` is
                    // the same thing as `ryryr?`
                    .unwrap_or(-1);
                // println!(
                //     "L{instruction_length:?},C{class_offset:?},k{class_index:?} | {class_colour:?} ?= {this_colour:?}"
                // );
                match (class_colour, this_colour) {
                    (-1, -1) => {}
                    (-1, _) => class_colour = this_colour,
                    (_, -1) => {}
                    (_, _) => {
                        if this_colour == class_colour {
                        } else {
                            continue 'instruction_lengths;
                        }
                    }
                }
            }
        }
        // if every class successfully checked without hitting the hitting `continue
        // 'instruction_lengths;`, then this instruction_length is OK
        return instruction_length as i64;
    }
    return barcode_length as i64;
}

fn read_barcodes() -> Vec<Vec<i64>> {
    let file_contents = std::fs::read_to_string("./data/day4_input.txt").unwrap();
    file_contents
        .lines()
        .map(|line| {
            line.chars()
                .map(|letter| {
                    if letter == 'r' {
                        0
                    } else if letter == 'o' {
                        1
                    } else if letter == 'y' {
                        2
                    } else if letter == 'g' {
                        3
                    } else if letter == 'b' {
                        4
                    } else if letter == 'v' {
                        5
                    } else {
                        -1
                    }
                })
                .collect()
        })
        .collect()
}
