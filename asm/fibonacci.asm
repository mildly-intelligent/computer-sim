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
        CMP %dx 30
        JL _loop ; loop

_end:
    INT 0x32

    HLT