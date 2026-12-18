# Optimization

Write up for the optimization tricks I had used throughout this 2026's Advent of Code.

## Day 01

**Naive solution**: Hashmap based counter. Maps ID to counts.

**Static array map**: Replaced hashmap using a static map.
Now each count sits at its own index. It is feasible to map everything flat like this
because the input numbers range are always 3 digits.
Actually 900 if you notice they're *always 3 digits* and never less so 100-999 inclusive.

**Unchecked get**: Replace all array indexing operations with unchecked indexing.

Safety: we guarantee the index is always within bounds ourselves.
The age old classic Rust optimization.

**SIMD**: Two parts to this. First is the parsing and second is the top-3 scan.

For the parsing, it boils down to reading in a full 256-bit (32 byte) vector at once and using
the fact that each input line consists of 4 bytes (3 for the number, 1 for newline).
Since that's a power of two, we can read in 8 lines at once (32 / 4 = 8).

For the top-3 scan, the counts array is padded to 1024 bytes and 32-byte aligned so it can be
loaded 32 bytes at a time with AVX2 (skipping indices 0..96 since 3-digit numbers start at 100).
A 4-way unrolled `_mm256_max_epu8` reduction finds the highest count across the array in ~30
vector instructions, followed by a horizontal max to broadcast that byte across a vector.
A second pass uses `_mm256_cmpeq_epi8` + `_mm256_movemask_epi8` to get a 32-bit bitmask of
every index matching that max, extracting each with `trailing_zeros()` (`mask &= mask - 1`)
and zeroing its slot in `counts`. Any tied winners are grabbed in the same pass, repeating until
3 winners are found.

For Part 2 (bottom-3 non-zero counts), the same scan works with `_mm256_min_epu8` by
initializing `counts` to `0xFF` (255) and incrementing with `wrapping_add(1)`. Unseen entries
stay at 255 while counts 1, 2, 3... map to 0, 1, 2..., so `_mm256_min_epu8` naturally ignores
unseen entries without any extra zero-masking.

## Day 02

...


## Day 10

I have yet to sink much effort into optimizing part 1,
as the biggest challenge still remains part 2.

### Part 2

**Naive solution**: Grid parsing using the `aocutils` crate I have.
Path using BFS. Closed state uses array of each robot's position.
Search space explodes, computation took 16 seconds on my hardware.

__A* instead of BFS__: Add the manhattan distance to the goal as a heuristic function.
This drops the runtime to several hundred miliseconds by virtue of the prioritization introduced by A* alone.

**Precomputed exact distance as heuristic**: Instead of using the manhattan distance, use a more accurate heuristic function.
This works as long as the heuristic function NEVER overestimates, and as long as the heuristic is consistent (h(u) <= w(u,v) + h(v))
References: https://en.wikipedia.org/wiki/Consistent_heuristic https://theory.stanford.edu/~amitp/GameProgramming/Heuristics.html

The more accurate distance function we're using in this case is the real distance from each cell to the goal rather than just the manhattan distance.
Easily computable by running a backwards BFS from the goal for each region's subregion / maze 
and noting down the distance as we pass through each traversable cell.

Dropped runtime down to around a hundred miliseconds.

**Hash better**: Turn array of vector positions into array of indices.

We use something simpler for the hash, rather than churning an array of 12 robot positions for a hash.

I noticed that hashmap operations were taking up a big chunk if not the majority of the runtime.
In light of that, a manually implemented hasher for the hashmap is made. But what to hash?

First off, storing all 12 positions isn't necessary as we have a simpler correspondence mapping.
Each position in the maze can be associated to a unique traversable cell.
Each one is then given a unique (incrementing) ID during the parsing stage.
This works because the maze size remains small, and every traversable cell can be given an index that fits within 16 bits (2 bytes).
That results in 12 * 2 = 24 bytes which is far smaller than 12 isize vectors 12 * 2 * 8 bytes = 192 bytes that are being hashed each time.

It can then be further compacted. The worst region in my input requires 9 bits, which with 12 mazes / subregions that is 108 bits at most.
That can easily fit in a u128 which is supported by my AVX2-compatible machine.

Runtime now at 55 miliseconds.

**Hash even better**: Avoid siphash. Use custom hashing function.

We do not need cryptographic security or any of those fancy properties. We need speed.

The hashing function can just collapse the u128 bit-packed indexed-position array into u64.
FxHash is what came to my mind first. But it had entropy issues.

Rust's hashmap (hashbrown swisstable implementation), uses the lower bits of a u64 hash to select its bucket group,
with the upper 7 bits of the hash as control tag for SIMD to quickly probe into a group.
The problem with FxHash is that it uses left rotate + XOR + multiply. Changes to lower bits of the original data are propagated upwards 
due to that, but changes to upper bits are not propagated downwards in the resulting hash.
So, if a robot's position that sits on the upper bits in the bit-packed indexed-position representation changes,
it wouldn't cause a hash change to the bottom bits. Thus landing both states in the same bucket,
and massively backing up the hashmap on probing.

The solution is to use a hash that propagates changes downwards and upwards equally, an avalanche in both directions.
and so I switched to doing a SplitMix64 styled hash. Runtime dropped down to 32 miliseconds.

**Dial's queue optimization for pathing**:
From looking at samply's results, the other thing taking up time is the BinaryHeap's operations.
Binary Heap is a general solution for Dijkstra pathing; it is useful if you're working on traversing variably-weighted graphs.
However, we're traversing a grid, and as such all of ours weights are 1, and our heuristic function only ever changes by -1 or +1.
So all in all, our net change in the F cost (G cost + H cost) is 0, 1, or 2.

And since our Binary Heap already pops in the order of lowest F cost first, that means we go through each cell with same F cost first
before moving to the next F cost. 
Which is a LOT. So instead of using a Binary Heap to churn through all that, since we know the other F costs we'll be having at most
by virtue of our delta range we figured out (0, 1, or 2), we can allocate a static number of those.
We allocate a static number of `Vec`s for current F cost, current F cost + 1, current F cost + 2, and we just cycle ring-buffer style.

This approach is known as Dial's optimization. The runtime has now dropped to 22 miliseconds.
