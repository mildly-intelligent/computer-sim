MOV %bx 0 ; F_n-2
MOV %ax 1 ; F_n-1

_loop:
    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %bx ; Get new n-1
    MOV %bx %cx ; Set n-2 to previous n-1

    JMP _loop ; loop