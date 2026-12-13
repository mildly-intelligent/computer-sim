_is_prime:
    MOV %cx 0x8000 ; Create counter at the front of the stack (the first prime)
    _loop0:
        MOV %bx %ax ; Create a copy of the current number
        REM %bx $%cx ; Check if the testing number is divisible by the nth prime
        CMP %bx 0
        JE _not_prime

        ADD %cx 2 ; Increment by two to get the next prime

        CMP %cx %sp ; If all primes don't divide, the number is prime
        JL _loop0
    ; Return 1 if prime
        MOV %dx 1
        RET
    _not_prime: ; Return 0 if composite
        MOV %dx 0
        RET

_start:
    PUSH 2 ; Start with the known prime, 2
    MOV %ax 3 ; Start trials at 3
    _loop1:
        CALL _is_prime ; Returns `1` if prime and `0` if not
        CMP %dx 1
        JE _if
        JMP _fi
        _if:
            CALL _push
        _fi:

        INC %ax
        CMP %ax 1000 ; Stop testing at 1000
        JL _loop1
    JMP _end

    _push:
        PUSH %ax
        RET

_end:
    INT 0x32
    HLT