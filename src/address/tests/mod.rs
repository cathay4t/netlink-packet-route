// SPDX-License-Identifier: MIT

#[cfg(test)]
mod display;
#[cfg(test)]
mod ipv4;
#[cfg(test)]
mod ipv6;
#[cfg(all(
    test,
    any(target_os = "linux", target_os = "fuchsia", target_os = "android")
))]
mod mctp;
#[cfg(all(
    test,
    any(target_os = "linux", target_os = "fuchsia", target_os = "android")
))]
mod phonet;
