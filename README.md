# Computer sim
A simulation of a 16-bit computer running on a custom assembly
Made for [Terra](https://terra.hackclub.com/)!
**This project was made without the use of generative AI!**

## What

- Functional assembler
  - Complete with 4 accessible general purpose registers
  - 16-bit memory addressing
  - Labels
  - Custom instruction set with 19 instructions
- 64kB functional ram
- Fully functioning interpreter

### Assembly
- The assembly used is kind of an unholy love child of AT&T and GNU with no real rhyme or reason.
- For a tutorial, see [here](HOW_TO.md)

## Why

I've always been fascinated with computer internals (one of my ideas this week was [LFS](https://www.linuxfromscratch.org/) or an OS of some kind) and I've actually tried simulating a computer before a *while* back (I also was more naive back then and thought AI wasn't the incarnation of evil so it was pretty sloppy) and I thought it would be fun to simulate one.
This project has also helped me a ton in learning Rust. My code here is probably 5x better than my code a couple weeks ago and there was much less brute-forcing references (I hate references)

## How to use

- Download the `release_v*.0.zip` file from the [release](https://github.com/mildly-intelligent/computer-sim/releases/tag/v3.0) and extract it.
  - **IMPORTANT**: The release file is the zip file with release in the name, **not** the one called "Source code" (sorry for not mentioning earlier)
- `cd` into the directory in your terminal.
- The `main` file *should* be executable.
  - If not, run the command `chmod +x ./main`
- Sample scripts are provided in `./assembly/`.
- To run a script type `./main <FILEPATH>` where `<FILEPATH>` is the path to the assembly script
- `INT` operations that print will be sent to stdout in the terminal
