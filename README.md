# Conway's Trefoil

While browsing through project ideas for a new project, I stumbled across this
`.gif`:

![The Game of Life on the surface of a toroidal trefoil knot](img/wikipedia_trefoil_knot_conways_game_of_life.gif)

This `.gif` demonstrates
[Conway's Game of Life](https://en.wikipedia.org/wiki/Conway's_Game_of_Life#Rules)
being 'played' on the surface of a Trefoil knot. Upon further browsing, I found
that the parametric equations for a
[Trefoil knot](https://en.wikipedia.org/wiki/Trefoil_knot) were as follows:

```math
\begin{align}
x = \sin t + 2 \sin 2t \\
y = \cos t - 2 \cos 2t \\
z = -\sin 3t
\end{align}
```

Additionally, there are parametric equations for the (2-3)-torus knot, which is
(equivalently) a Trefoil knot:

```math
\begin{align}
x = (2 + \cos 3t) \cos 2t \\
y = (2 + \cos 3t) \sin 2t \\
z = \sin 3t
\end{align}
```

This is a particular implementation of the more generalized
[(p-q)-torus knot](https://en.wikipedia.org/wiki/Torus_knot), whose parametric
equations are as follows:

```math
\begin{align}
x = r \cos (p\phi) \\
y = r \sin (p\phi) \\
z = - \sin (q\phi) \\
r = \cos (q\phi) \\
\forall \phi \in (0, 2\pi)
\end{align}
```

As such, this project implements Conway's Game of Life on parametrized knot
surface topologies.

## Progress

The following are a few snapshots of the project as I progressed.

| Image                      | Notes                                                                                                                                                                                                                                                   |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ![img](img/progress01.png) | The first thing I did was create a `MultiMeshInstance3D` to quickly and efficiently render the new points. I spent a decent amount of time playing with differing parameterizations. This image is of 100 points spread across the (2,3)-torus knot.    |
| ![img](img/progress02.png) | With higher-order knot topologies, increasing point count is a requirement for visibility. This is the (2,9)-torus knot, with 10,000 points being rendered (all on the CPU).                                                                            |
| ![img](img/progress03.png) | Out of curiosity, I attempted to stress out my CPU by adding spotlights (so, light computations and shadow computations), as well as increasing the point count to 100,000. This is the (4,5)-torus knot running at a movie-quality 24 FPS as a result. |

## Features

- [ ] A rendered knot's surface topology, fractionalized into grid displays
- [x] An orbital camera supporting simple keyboard-input motion around the
      rendered knot's surface
- [ ] Rendered x, y, z axes demonstrate orientation visually
- [ ] Ray-casting with the mouse input allows to mark cells as "alive" or "dead"
- [ ] Input controls support increasing or decreasing the simulation speed, as
      well as playing/pausing the simulation
- [ ] Text inputs support inputting P and Q parameter values to change the
      toroid's shape

## Development

This project is built with [Godot 4](https://godotengine.org) and
[Rust](https://rust-lang.org), using [Godot-Rust](https://godot-rust.github.io)
to link the two. In order to run this, you need `godot` or `godot4`, as well as
Rust (`cargo`), in your system path.

To run the project, you can simply run:

```zsh
# Build the Rust dynamic-link library (.dll)
cd rust/
cargo build

# Run the game
cd ../godot/
godot4  # Or godot, depending on the executable's name
```

While developing, you can consistently re-build the debug binary with
`watchexec`:

```zsh
cargo install watchexec-cli
cd rust/
watchexec -c -w src -e rs "cargo build"
```
