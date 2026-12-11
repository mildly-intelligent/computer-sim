_start:
    MOV $0x6000 0x333A
    INT 0x30

    MOV %ax 6437
    MOV %dx %ax
    ADD %dx 64
    
    INT 0x31

    MOV $0x6000 3
    INT 0x31

    HLT