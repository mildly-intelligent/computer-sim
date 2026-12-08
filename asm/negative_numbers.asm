_good:
    HLT
_bad:
    JMP _bad

_start:
    MOV +%ax -85
    ADD +%ax 5
    CMP +%ax -80

    JE _good
    JMP _bad