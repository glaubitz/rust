# sh4-unknown-linux-gnu

**Tier: 3**

Hitachi SH4 Linux

## Target Maintainers

[@glaubitz](https://github.com/glaubitz)

## Requirements

This target requires a Linux/sh4 build environment for cross-compilation which
is available on Debian and Debian-based systems, openSUSE and other distributions.

On Debian, it should be sufficient to install a g++ cross-compiler for the sh4
architecture which will automatically pull in additional dependencies such as
the glibc cross development package:

```text
# apt install g++-sh4-linux-gnu
```

Binaries can be run using QEMU user emulation. On Debian-based systems, it should be
sufficient to install the package `qemu-user-static` to be able to run simple static
binaries:

```text
# apt install qemu-user-static
```

To run more complex programs, it will be necessary to set up a Debian/sh4 chroot with
the help of the command `debootstrap`:

```text
# apt install debootstrap debian-ports-archive-keyring
# debootstrap --keyring=/usr/share/keyrings/debian-ports-archive-keyring.gpg --arch=sh4 unstable debian-sh4 http://ftp.ports.debian.org/debian-ports
```

This chroot can then seamlessly entered using the normal `chroot` command thanks to
QEMU user emulation:

```text
# chroot /path/to/debian-sh4
```

To get started with native builds, which are currently untested, a native Debian/sh4
system can be installed either on real hardware such as the Sega Dreamcast, the LANDISK
NAS system or the NextVoD set-top box or emulated environments such as QEMU version 0.11.0
or newer or the Flycast and redream Sega Dreamcast emulators.

debian-installer images for installation are provided by the Debian Ports team and can be
obtained from the Debian CD image server available at:

[https://cdimage.debian.org/cdimage/ports/debian-installer/2024-12-24/sh4/](https://cdimage.debian.org/cdimage/ports/debian-installer/2024-12-24/sh4/)

Documentation for Debian/sh4 is available on the Debian Wiki at:

[https://wiki.debian.org/SH4](https://wiki.debian.org/SH4)

Support is available either through the `debian-superh` mailing list:

[https://lists.debian.org/debian-superh/](https://lists.debian.org/debian-superh/)

or the `#debian-superh` IRC channel on OFTC network.

Very active discussion around SuperH takes places in the [https://discord.gg/xpmpt6as8/](Simulant Discord).

## Building

The codegen for this target should be built by default.

## Cross-compilation

This target can be cross-compiled from a standard Debian or Debian-based, openSUSE or any
other distribution which has a basic sh4 cross-toolchain available.

## Testing

Currently there is no support to run the rustc test suite for this target.

## Building Rust programs

Rust programs can be built for that target:

```text
rustc --target sh4-unknown-linux-gnu your-code.rs
```

Very simple programs can be run using the `qemu-sh4-static` program:

```text
$ qemu-sh4-static your-code
```

For more complex applications, a chroot or native (emulated) Debian/sh4 system are required
for testing.
