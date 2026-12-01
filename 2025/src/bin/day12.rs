use aoc_2025::*;

const DAY: u8 = 12;

fn main() {
    let raw_input = read_demo(DAY);
    let raw_input = read_input(DAY);

    let raw_sections: Vec<&str> = raw_input.split("\n\n").collect();

    let mut shapes: Vec<Vec<Vec<char>>> = vec![];

    let mut fields: Vec<((usize, usize), Vec<usize>)> = vec![];

    for sec in raw_sections {
        let mut lines_iter = sec.lines();
        if lines_iter.next().unwrap().ends_with(":") {
            // Field
            shapes.push(lines_iter.map(|l| l.chars().collect()).collect());
        } else {
            for line in sec.lines() {
                let (l, r) = line.split_once(": ").unwrap();
                let (ll, lr) = l.split_once("x").unwrap();
                let shape = (ll.parse().unwrap(), lr.parse().unwrap());
                let r_parsed = r.split(" ").map(|n| n.parse().unwrap()).collect();
                fields.push((shape, r_parsed));
            }
        }
    }

    let occupied_nos: Vec<usize> = shapes.iter().map(|f| f.iter().flatten().filter(|c| **c == '#').count()).collect();

    let mut eliminated = 0;
    let mut trivial = 0;
    for (dimensions, required_shapes) in fields.iter() {
        let spots_required: usize = required_shapes.iter().enumerate().map(|(i, n)| occupied_nos[i] * *n).sum();
        if spots_required > dimensions.0 * dimensions.1 {
            eliminated += 1;
        } else {
            // We have to do more work
            // See if we can simply fill them losely
            let required_simple = required_shapes.iter().sum::<usize>();
            if required_simple <= (dimensions.0 / 3) * (dimensions.1 / 3) {
                trivial += 1;
            }
            // If this wasn't enough (it is), we could combine some combinations of shapes by hand and fit them first and only do the rest stupidly
            // e.g. 2x shape 0 makes one 3x4 block, 1x shape 0, 1x shape 2 and 1x shape 5 make one block of 3x6
            //      groups of 3x shape 3 can be combined to make a line of (n*3+1) * 7, you can save on two empty spots if you combine 2x shape 3 to 
        }
    }

    assert_eq!(eliminated+trivial, fields.len());
    

    let result1 = trivial;
    println!("Result 1: {}", result1);

    let result2 = 0;

    println!("Result 2: {}", result2);

}