# Computer sim
A simulation of a 16-bit computer running on a custom assembly
Made for [Terra](https://terra.hackclub.com/)!
This project was made without the use of generative AI

## What

- Functional assembler
  - Complete with 4 accessible general purpose registers
  - 16-bit memory addressing
  - Labels
  - Custom instruction set
- 64kB functional ram
- The functionality of the instructions have not all been completed yet so running does not yet work

### Assembler example
Assembly:
```assembly
MOV %bx 0 ; F_n-2
MOV %ax 1 ; F_n-1

_loop:
    PUSH %ax ; Store number to stack

    MOV %cx %ax ; Store prev number
    ADD %bx ; Get new n-1
    MOV %bx %cx ; Set n-2 to previous n-1

    JMP _loop ; loop
```
Output:
```
0x13 0b01_11 0x01 0x0000
0x13 0b01_11 0x00 0x0100
0x10 0b01_00 0x00
0x13 0b01_01 0x20 0x00
0x0A 0b01_00 0x01
0x13 0b01_01 0x01 0x02
0x14 0b11_00 0x0A00
```

## Why

I've always been fascinated with computer internals (one of my ideas this week was [LFS](https://www.linuxfromscratch.org/) or an OS of some kind) and I've actually tried simulating a computer before a *while* back (I didn't abhor AI back then so it was quite sloppy) and I thought it would be fun to simulate one.
This project has also helped me a ton in learning Rust. My code here is probably 5x better than my code a couple weeks ago and there was much less brute-forcing references (I hate references)

## How to use

- Download the `.zip` file from the [release](https://github.com/mildly-intelligent/computer-sim/releases/tag/v1.0) and extract it.
- The `assembly` file *should* be executable
  - If not, run the command `chmod +x ./assembly` in the directory with the file
- Simply run the executable with a filepath to some assembly (examples are provided in the `.zip`)
