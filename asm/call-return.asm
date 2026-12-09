_push:
    MOV $%bx %ax
    ADD %bx 2
    RET

_pop:
    MOV %dx $%bx
    SUB %bx 2
    RET

_start:
    MOV %bx 0x0000

    MOV %ax 0x5434
    CALL _push
    
    MOV %ax 0x6432
    CALL _push
    
    MOV %ax 0x2415
    CALL _push

    CALL _pop
    CALL _pop
    HLT