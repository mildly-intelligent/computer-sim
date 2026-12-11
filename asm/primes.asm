_is_prime:
    MOV %cx 0x8000
    _loop0:
        MOV %bx %ax
        REM %bx $%cx
        CMP %bx 0
        JE _not_prime

        ADD %cx 2

        CMP %cx %sp
        JL _loop0
    ; Return 1 if prime
        MOV %dx 1
        RET
    _not_prime: ; Return 0 if composite
        MOV %dx 0
        RET

_start:
    PUSH 2
    MOV %ax 3
    _loop1:
        CALL _is_prime
        CMP %dx 1
        JE _if
        JMP _fi
        _if:
            CALL _push
            JMP _fi
        _fi:

        INC %ax
        CMP %ax 1000
        JL _loop1
    JMP _end

    _push:
        PUSH %ax
        RET

_end:
    MOV $0x6000 1
    INT 0x32
    HLT