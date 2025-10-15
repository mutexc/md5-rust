## Algo
    2. Break up input into 512-bit blocks (16 dwords(32bits)).
    3. Input is padded making it divisible by 512.
    4. Padding:
        . a single bit '1' is appended to the message.
        . fill with zeros until length is congruent to 448 mod 512.
        . append length of original message as a 64 bits little-endian integer.
    
    5. Initialize md5 state with any four 32-bit variables (inited to specific constants)
        . A = 0x67452301
        . B = 0xefcdab89
        . C = 0x98badcfe
        . D = 0x10325476
    
    6. Process original message in 512-bit block.
        . Each block is divided into sixteen 32-bit little-end 'words': M[0] to M[15]
        . call state Initializer on local a, b, c, d
        . run 64 ops grouped into 4 rounds of 16 steps
    

    1. Produce Fixed 128 Bits output.
