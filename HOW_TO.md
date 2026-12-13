# How to use this unholy abomination

## Notes

- The program **must** have a `_start` [label](#labels). This is where the program will begin execution

## Instruction calls

An instruction call is a line of assembly that runs an instruction with some [operands](#operands).
The syntax is as follows:
```assembly
<INSTRUCTION> [DESTINATION] [SOURCE]
```
Where
- `<INSTRUCTION>` is the name of the instruction (in all-caps). See [instruction set](#instruction-set) for a list of instructions.
- `[DESTINATION]` is the first operand
    - in instructions that have two arguments, this is typically the "destination" of an instruction
(e.g. where to place a value in a `MOV` call),
- and `[SOURCE]` is the second operand
    - in instructions that have two arguments, this is typically the value to use
(e.g. what value to add to a register in a `ADD` call)

## Operands

An operand is essentially an argument to a function. It can be one of the following types:
- **Immediate**: A constant unsigned 16-bit value
    - Either `0x____` for hexadecimal, or `__` for decimal
- **Signed Immediate**: A constant signed 16-bit value
    - Can be either hexadecimal or decimal
    - MUST be prefixed with either `+` or `-` depending on sign
- **Register**: A reference to one of the CPU's [registers](#registers)
    - Use `%__`
- **Signed Register**: Access the contents of a register as a signed number
    - Use `+%__`
- **Address**: A reference to RAM at some address
    - Must be a hexadecimal number in the format `$0x____`
- **Register Address**: Uses the contents of a register as an address in RAM
    - Use `$%__`
- **Label**: A predefined point in the code, see [labels](#labels) for more details
    - Prepended with an underscore

### Registers

A register is a 16-bit value that is stored in the CPU.
There are four registers for general purpose use and 3 specialized registers.

**General**:
- **`%ax`**
- **`%bx`**
- **`%cx`**: Typically the index of a loop
- **`%dx`**: Typically the return value from a `CALL` `RET` structure

**Special**:
- **`%sp`** - Stack pointer: The address of the head of the [stack](#stack)
- **`%ip`** - Instruction pointer: The index of the program ROM the CPU is currently at
- **`%flags`**: See [flags](#flags) for details

#### Flags

A flag is a binary value set by certain instructions. The flags available are:
- **`EQ`**: Set by `CMP` when the two values are equal
- **`GT`**: Set by `CMP` when the first value is greater than the second
- **`LT`**: Set by `CMP` when the first value is smaller than the second
- **`OF`**: Set when an arithmetic operation results in a value outside of its range
    - The range for unsigned numbers is (inclusive) 0 - 65535
    - The range for signed numbers is (inclusive) -32768 - 32767
- **`ZF`**: Set when an arithmetic operation results in a zero
- **`_S`**: The underscore can be one of `A`, `B`, `C`, `D`.
This is set when the corresponding register is signed

### Labels

A label is a marker to a point in the code. You can then use a [jump instruction](#jumps) to move the `%ip` to that point.
```asm
_example: ; Create a new label named "_example"
    JMP _example ; Jumps to the label "_example"
```

The start label is special and MUST be set. This label is where the program will start.


## Instruction Set

The following instructions are defined:

- **`NOP`**: Does nothing
---
- **`MOV`**: Moves the source into the destination (for example, writing to memory or setting a register)
- **`PUSH`**: Appends a value to the [stack](#stack)
- **`POP`**: Removes the value at the end of the stack
- **`CALL`**: Like `JMP` but it appends the location of the call to the [call stack](#call-stack)
- **`RET`**: Returns to the top of the call stack
---
- **`ADD`**: Addition
- **`SUB`**: Subtraction
- **`REM`**: Modulo
- **`NEG`**: Negates the value (if signed)
- **`INC`**: Increment
- **`DEC`**: Decrement
- **`CMP`**: Compares two values and sets flags according to the ordering
---
- **`JMP`**: Unconditionally moves the `%ip`
- Conditional jumps: Jumps if some flag is set (see [here](#conditional-jumps))
---
- **`HLT`**: Halts the program

### Conditional Jumps

These function similar to `JMP` but will only trigger if some condition is met

- **`JE`**: Jumps if the `EQ` flag is set
- **`JNE`**: Jumps if the `EQ` flag is *not* set
- **`JG`**: Jumps if the `GT` flag is set
- **`JL`**: Jumps if the `LT` flag is set
- **`JO`**: Jumps if the `OF` flag is set
- **`JZ`**: Jumps if the `ZF` flag is set

## Memory

The computer's ram is what stores long-term data.
It is split into 5 sections.
Sections all have permissions set for direct manipulation, written the same as UNIX file permissions.
Accessing data via other methods (such as `PUSH`) are not bound to permissions.
A list of sections (and permissions) can be found here:
- **`$0x0000` - `$0x5FFF`**: `RW` Main memory, can store arbitrary data at an arbitrary position using `MOV`.
- **`$0x6000` - `$0x7FFF`**: `-W` Output buffer, used by [interrupts](#interrupts).
- **`$0x8000` - `$0xCFFF`**: `R-` Stack, see [here](#stack).
- **`$0xD000` - `$0xDFFF`**: `--` Call stack, see [here](#call-stack). (The final two bytes are used as the stack pointer)
- **`$0xE000` - `$0xFFFF`**: `R-` Program ROM, stores the assembled machine code.

### Stack

The stack is a list of values stored in memory. You can append/remove values from the end of the stack using `PUSH`/`POP`.
The address of the end of the stack is stored in the `%sp` register (called the stack pointer).

#### Call Stack

The call stack is a type of stack that stores a list of locations where `CALL` is used.
The call stack pointer is not stored as a register, rather the final two bytes of the call stack (`$0xCFFE`) are used as the stack pointer.

## Interrupts

An interrupt is an action that will do something outside of the CPU, (for instance, printing to the terminal).
Interrupts are accessed with the `INT` instruction followed by a code.
Interrupts will operate on data in the output buffer (`$0x6000`-`$0x7FFF`).
Codes are 6-bit numbers where the first two determine its category, defined as follows:
- **`0b00____`**: Errors, will halt the program with an error code determined by the last four-bits
- **`0b01____`**: Warnings, will display a warning code determined by the last four bits in the terminal without halting
- **`0b10____`**: Unused
- **`0b11____`**: Actions, perform an [external action](#actions) determined by the last four bits

### Actions

- `0000`: Print contents of the output buffer as ASCII
- `0001`: Prints the value of a register, defaults to `%ax` but will use the index at `$0x6000` if valid
- `0010`: Prints the stack, uses `$0x6000` to determine the base to print in (defaults to decimal)
    - 0: Decimal
    - 1: Hexadecimal
    - 2: Binary

## Idioms

Here's a list of some common programming tasks in first Rust, then this assembly

### Setting a variable
```rust
let a: u16 = 45
```
```asm
MOV %ax 45
```

### If else
```rust
if a > b {
    // Do action A
} else {
    // Do action B
}
```
```asm
CMP %ax %bx
JG _if
JMP _else
_if:
    ; Do action A
JMP _fi
_else:
    ; Do action B
_fi:
```

### Loops
#### Infinite
```rust
loop {
    // Do something
}
```
```asm
_loop:
    ; Do something
    JMP _loop
```

#### Finite
```rust
for i in 0..10 {
    // Do something
}
```
```asm
MOV %cx 0
_for:
    ; Do something

    INC %cx
    CMP %cx 10
    JL _for
```

### Functions
```rust
fn add(a: u16, b: u16) -> u16 {
    return a + b
}

fn main() {
    assert_eq!(add(7, 3), 10);
    // Code continues here if true
}
```
```asm
_add:
    MOV %dx %ax
    ADD %dx %bx

    RET

_start:
    MOV %ax 7
    MOV %bx 3
    CALL _add
    
    CMP %dx 10
    JNE _end
    ; Code continues here if true

_end:
    HLT
