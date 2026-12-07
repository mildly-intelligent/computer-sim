_start:
    MOV %ax 1 ; Set accumulator to 1
    ADD %ax 1 ; add 1
    MOV $0x0000 %ax; Move value into memory

    HLT
