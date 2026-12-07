_is_prime:
    MOV %dx 0x8000
    _loop0:
        MOV %bx %ax
        REM %bx $%dx
        CMP %bx 0
        JE _not_prime

        ADD %dx 2

        CMP %dx %sp
        JL _loop0
    MOV %dx 1
    JMP _contd
    _not_prime:
        MOV %dx 0
        JMP _contd
        ; RET 0

_start:
    PUSH 2
    MOV %ax 3
    _loop1:
        ; CALL _is_prime %dx
        JMP _is_prime
        _contd:
        CMP %dx 1
        JE _push

        INC %ax
        JMP _loop1
    HLT
    _push:
        PUSH %ax
        INC %ax
        JMP _loop1