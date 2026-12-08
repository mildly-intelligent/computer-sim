_start:
    MOV +%ax -32
    ADD +%ax +21
    CMP +%ax -11
    JNE _fail

    ADD +%ax +58
    CMP +%ax +47
    JNE _fail

    HLT

_fail:
    JMP _fail