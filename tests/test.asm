BITS 16

start:
    mov dx, 0x3f8
    mov al, 'H'
    out dx, al
    mov al, 'e'
    out dx, al
    mov al, 'l'
    out dx, al
    mov al, 'l'
    out dx, al
    mov al, 'o'
    out dx, al
    mov al, 10 ; newline
    out dx, al
    
    hlt
