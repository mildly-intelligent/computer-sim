MOV %bx 0 ; F_n-2
MOV %ax 1 ; F_n-1

MOV %dx 0 ; initialize index
_loop:
    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    JO _overflow
    MOV %bx %cx ; Set %bx to %cx

    PUSH %ax ; Store number to ram

    INC %dx
    CMP %dx 15
    JL _loop ; loop

_overflow:
    HLT