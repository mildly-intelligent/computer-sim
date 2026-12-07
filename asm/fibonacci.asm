_start:
    MOV %bx 0 ; F_n-2
    MOV %ax 1 ; F_n-1

    MOV %dx 0 ; initialize index
    PUSH %bx
    _loop:
        PUSH %ax ; Store number to ram

        MOV %cx %ax ; Store prev number
        ADD %ax %bx ; Add %bx to %ax
        JO _end
        MOV %bx %cx ; Set %bx to %cx

        INC %dx
        CMP %dx 15
        JL _loop ; loop

_end:
    ; Very important step:
    MOV $0x0500 0x726D
    MOV $0x0502 0x7272
    MOV $0x0504 0x2070
    MOV $0x0506 0x726D
    MOV $0x0508 0x6172
    MOV $0x050A 0x776F
    MOV $0x050C 0x7E77
    MOV $0x050E 0x007E

    HLT