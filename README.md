## Optimizations

- Bruteforce approach :

  ```log
  197.94s user 3.05s system 100% cpu 3:20.86 total
  ```

- Using a `HashMap` instead of the `BTreeMap`, for insertion operations :
  > Along with the code optimization options specified to Cargo and RustC.

  ```log
  105.58s user 3.83s system 99% cpu 1:49.86 total
  ```

- Skipping `UTF8 parsing` :

  ```log
  80.94s user 2.50s system 99% cpu 1:24.01 total
  ```

- Mmapping the file, and, advising the Kernel that we'll sequentially read the corresponding memory
  region :

  ```log
  55.74s user 0.85s system 99% cpu 0:56.98 total
  ```

- Custom temperature parsing logic :

  ```log
  48.45s user 2.72s system 95% cpu 0:53.40 total
  ```

- Replacing `split_first( )`s by SIMD optimized operations :

  ```log
  57.56s user 2.03s system 96% cpu 1:01.55 total
  ```

- [Replacing `split_first( )` by a simple for loop, to find the position of the semicolon in the line](https://youtube.com/watch?v=g2EKNXKKGM4&lc=UgyA49zIv1jJZrW6ZwB4AaABAg) :

  ```log
  43.54s user 1.11s system 99% cpu 0:44.84 total
  ```

> I changed the underlying machine at this point : from a `ThinkPad` to `Macbook Air M2`. Sorry!
> In the new machine, it takes `29.89s` to run the program. Maybe, we're benefiting off the large
> registers of `Macbook Air M2`.

- Using a custom dumb but fast hash function, which doesn't consider collisions :

  ```log
  28.37s user 2.44s system 59% cpu 0:51.52 total
  ```

## References

- [impl Rust: One Billion Row Challenge (live version)](https://www.youtube.com/watch?v=g2EKNXKKGM4)

- [The One Billion Row Challenge](https://www.morling.dev/blog/one-billion-row-challenge/)

- [Into The Fray With SIMD](https://www.cs.umd.edu/users/meesh/411/website/projects/SIMDproj/project.html)

- [How to profile your C code using gprof and linux perf](https://www.youtube.com/watch?v=kjcg0R49qu0)
