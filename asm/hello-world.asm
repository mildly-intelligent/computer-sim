; Hello world program
; This program should write "Hello, world!" to the start of RAM

_start:
    MOV $0x0000 0x6548 ; 'He'
    MOV $0x0002 0x6C6C ; 'll'
    MOV $0x0004 0x2C6F ; 'o,'
    MOV $0x0006 0x5720 ; ' w'
    MOV $0x0008 0x726F ; 'or'
    MOV $0x000A 0x646C ; 'ld'
    MOV $0x000C 0x21   ; '!'