MOV %bx 0 ; F_n-2
MOV %ax 1 ; F_n-1

_loop:
    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx


    PUSH %ax ; Store number to ram

    MOV %cx %ax ; Store prev number
    ADD %ax %bx ; Add %bx to %ax
    MOV %bx %cx ; Set %bx to %cx

    ; JMP _loop ; loop

HLT