; Hello world program
; This program should write "Hello, world!" to the start of RAM

_data:
    PUSH 0x21   ; '!'
    PUSH 0x646C ; 'ld'
    PUSH 0x726F ; 'or'
    PUSH 0x5720 ; ' w'
    PUSH 0x2C6F ; 'o,'
    PUSH 0x6C6C ; 'll'
    PUSH 0x6548 ; 'He'
    RET

_start:
    CALL _data

    MOV %cx 0x6000
    _while0:
        POP %ax
        MOV $%cx %ax

        ADD %cx 2
        CMP %sp 0x8000
        JNE _while0
    
    INT 0x10
    HLT