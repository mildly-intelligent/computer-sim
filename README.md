# Computer sim
A simulation of a 16-bit computer running on a custom assembly
Made for [Terra](https://terra.hackclub.com/)!
This project was made without the use of generative AI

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
For example:
```assembly
MOV %bx 0 ; F_n-2
MOV %ax 1 ; F_n-1

MOV %dx 0 ; Initialize loop index
_loop:
  PUSH %ax ; Store number to stack

  MOV %cx %ax ; Store prev number
  ADD %ax %bx ; Add n-2 to n-1
  MOV %bx %cx ; Set n-2 to previous n-1

  ; Loops 25 times
  INC %dx    ; Adds 1 to index
  CMP %dx 25 ; Compares the index to 25
  JL _loop   ; Loops if the index is less than 25
```

## Why

I've always been fascinated with computer internals (one of my ideas this week was [LFS](https://www.linuxfromscratch.org/) or an OS of some kind) and I've actually tried simulating a computer before a *while* back (I didn't abhor AI back then so it was quite sloppy) and I thought it would be fun to simulate one.
This project has also helped me a ton in learning Rust. My code here is probably 5x better than my code a couple weeks ago and there was much less brute-forcing references (I hate references)

## How to use

- Download the `.zip` file from the [release](https://github.com/mildly-intelligent/computer-sim/releases/tag/v2.0) and extract it.
- `cd` into the directory in your terminal.
- The `main` file *should* be executable.
  - If not, run the command `chmod +x ./main`
- Sample scripts are provided in `./assembly/`.
- To run a script type `./main <FILEPATH>` where `<FILEPATH>` is the path to the script
- You should get the ending state of the CPU printed to the terminal
