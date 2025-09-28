# What?
A heapless qrcode generator thats not easy to work with.
Why? To reduce compiled binary size and complexity, the size and error correction level must be chosen at compile-time, rather than automatically.

This is useful in instances where there are tight memory constraints and no heap. 

heavy inspiration from: https://github.com/kennytm/qrcode-rust

# Goals:
- Create a relatively small
- no_std
- no alloc
- compiled binary < 5kb