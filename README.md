# Naive n-body simulation

![alt text](docs/screenshot.png "Screenshot")

This is a naive algorithm that simulates attraction between objects dependent on their mass, plastic collisions, etc.

This is bad code. Don't use this in real games. It's O(n^2) complexity, and doesn't leverage any linear algebra power. The only thing fast in it is pyglet, numba and a few simplifications in the computations.

## Why?

* To show that it's easy, fast, and fun. Easy relatively speaking. If you're not comfortable with looping through lists while manipulating them, this might seem complex, but don't let that deter you from learning.

* To show the power of Rust

* To show that pretty stuff doesn't have to be thousands of lines of code


## How to run?
Clone this repository

```bash
git clone https://github.com/apisarenco/naive-n-body-sim.git
```

The project requires `uv` for python and project management, and a `rust` toolchain to compile the Rust code.

### Install Rust

The best way to manage Rust is through `rustup`: [https://rust-lang.org/tools/install/](https://rust-lang.org/tools/install/). Follow the link for the easy one-command installer.

Then install and use the latest stable release of the Rust toolchain:

```bash
rustup toolchain install stable
```

### Install `uv`

[https://docs.astral.sh/uv/getting-started/installation/](https://docs.astral.sh/uv/getting-started/installation/) has a few easy ways to install `uv` for your OS. Once it is there, you're done.


### Install the project

```bash
uv sync
```

### Run

```bash
uv run python main.py
```

