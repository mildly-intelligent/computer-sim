# Computer sim
A simulation of a 16-bit computer running on a custom assembly
This project was made without the use of generative AI

## Features

- Functional assembler
  - Complete with 4 accessable general purpose registers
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
