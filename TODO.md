# TODO

Review findings from a codebase audit. Each item tracks either a concrete bug
or a worthwhile improvement. Items under "Needs maintainer feedback" involve
public API additions or changes to intentional formatting/validation policy and
are intentionally left open.

## Core, address, neighbour

- [x] Android omits `AddressFamily::Ib` and `AddressFamily::Mpls`, and MPLS
      route decoding is disabled on Android even though the kernel ABI values
      are valid there.
- [x] Linux-only address, neighbour, route, and tc tests use Linux-only
      `AddressFamily` variants without target gates and fail to compile on
      FreeBSD/Android test builds.
- [x] `NFEA_DONT_REFRESH` accepts a non-empty payload during parsing even
      though the kernel defines it as `NLA_FLAG`.
- [x] `NeighbourState::from_str` cannot parse the `other(0x...)` form that its
      `Display` implementation emits for unknown bits.
- [ ] `AddressFamily` on FreeBSD omits real FreeBSD families exposed by libc
      (`AF_SLOW` through `AF_INET6_SDP`), so they only appear as `Other`.
      Needs maintainer feedback for the additive public variants.
- [ ] `NeighbourAddress` has no typed MCTP EID representation even though
      `AddressFamily::Mctp` is modeled. Needs maintainer feedback on naming
      and API shape.
- [x] Misleading diagnostics and documentation: neighbour unknown-attribute
      context says "link", `NDTA_PARMS` error names the wrong attribute
      family, `neighbour_table` header comment names `rtgenmsg`, and `lib.rs`
      claims every feature has the same name as its module.

## Link core, AF_SPEC, SR-IOV

- [x] `link_state::State::from_str` cannot parse the numeric `Other` form
      produced by `Display`.
- [x] `VlanProtocol::from_str` cannot parse the numeric `Other` form produced
      by `Display`.
- [x] `LinkExtMask` is missing the `RTEXT_FILTER_NAME_ONLY` flag.
- [x] Bridge CFM/MRP parsers silently truncate MAC/MAID fields longer than
      their exact kernel lengths instead of rejecting them.
- [ ] Bridge CFM/MRP inner parsers drop unknown child attributes and accept
      inconsistent lengths. Needs maintainer feedback for the public API
      change needed to preserve unknown children.
- [x] `LinkAttribute::IfAlias` emits a one-byte NUL for `""` instead of the
      zero-length payload the kernel uses to clear an alias.
- [ ] XDP `IFLA_XDP_DRV_PROG_ID`, `IFLA_XDP_SKB_PROG_ID`, and
      `IFLA_XDP_HW_PROG_ID` parse errors all report the wrong attribute name.
- [ ] `IFLA_STATS` and `IFLA_STATS64` parsing redundantly expands and copies
      the payload before parsing it.
- [ ] `VfInfoGuid::parse` accepts malformed payload lengths 13..15 as the
      12-byte layout and silently ignores trailing bytes.

## Link info

- [ ] `InfoBond::NsIp6Target` drops `NLA_F_NESTED` when emitting.
- [ ] `VecLinkInfo::parse` requires `IFLA_INFO_KIND` before
      `IFLA_INFO_DATA`/`XSTATS` and slave kind before slave data, unlike the
      kernel and its own emitter.
- [ ] `InfoBond` silently ignores malformed or wrong-family
      `ARP_IP_TARGET`/`NS_IP6_TARGET` children, and child index conversion can
      wrap for very long lists.
- [ ] `InfoBond` loses unknown target children and original slot indices on
      parse/emit. Needs maintainer feedback for the richer public API shape.
- [ ] `CanBitTimingConst` parses a 16-byte non-NUL name but refuses to emit
      it, breaking parse/emit round-tripping.
- [ ] Fixed-size struct parsers accept trailing bytes or return inconsistent
      length errors for `BridgeId`, CAN timing/mode/counter structs,
      `BridgeBooleanOptions`, and `InfoRmNet`.
- [ ] `InfoXfrm` lacks a typed `IFLA_XFRM_COLLECT_METADATA` flag. Needs
      maintainer feedback for the additive variant.
- [ ] GRE lacks typed `IFLA_GRE_IGNORE_DF` and `IFLA_GRE_FLAGS` attributes.
      Needs maintainer feedback for the additive variants.
- [ ] Geneve lacks typed `IFLA_GENEVE_PORT_RANGE` and
      `IFLA_GENEVE_GRO_HINT` attributes. Needs maintainer feedback for naming
      and struct shape.
- [ ] CAN lacks typed const/XL attributes and typed CAN device xstats. Needs
      maintainer feedback on naming and representation.
- [ ] Nested peer `LinkMessage` parsing for veth/vxcan/netkit has no recursion
      depth limit and can overflow the stack on malformed input.
- [ ] Many enums with `Other` variants have `Display`/`FromStr` round-trip
      mismatches and inconsistent numeric fallback behavior across modules.
      Needs maintainer feedback on the desired convention.

## Route

- [ ] `Seg6LocalAction::from(0)` returns `Other(0)` instead of `Unspec`.
- [ ] `Seg6LocalSrh` accepts non-type-4 routing headers on parse and emits
      non-type-4 routing headers instead of validating the SRH type.
- [ ] Multi-option Geneve emission packs all options into one attribute,
      which the kernel parses by overwriting duplicate child attributes. Needs
      maintainer feedback on request-versus-dump representation.
- [ ] `RouteProtocol` display strings differ from iproute2/kernel names for
      several variants. Needs maintainer feedback on desired output.
- [ ] `RouteLwTunnelOpt` display repeats `geneve_opts`/`vxlan_opts` before
      each entry and does not match iproute2 formatting. Needs maintainer
      feedback on output behavior.
- [ ] `RouteAttribute::FlowLabel` accepts and emits values outside the 20-bit
      IPv6 flow label range.
- [ ] `RouteNextHopFlags` display omits unknown bits and uses a different flag
      order from iproute2. Needs maintainer feedback on output behavior.
- [ ] Confirm emit-time validation policy for `RouteMplsTtlPropagation`,
      `RouteXfrmTunnel` zero IDs, and `Ioam6TraceHdr` semantic limits. Needs
      maintainer feedback.

## Rule

- [ ] `RuleAttribute::Dscp` and `DscpMask` emit values outside the 6-bit
      kernel mask, and the existing UAPI test fixture uses an invalid mask
      value.
- [ ] `RuleUidRange` parse error says "port range" instead of "uid range".

## Stats

- [ ] Malformed `IFLA_OFFLOAD_XSTATS_HW_S_INFO` entries abort decoding the
      whole stats message instead of preserving the malformed entry as raw.

## TC

- [ ] Flower `ct_label`/`ct_label_mask` parsing rejects valid short payloads
      that the kernel accepts and zero-fills.
- [ ] `TCA_POLICE_RATE`/`TCA_POLICE_PEAKRATE` accept and emit rate tables of
      arbitrary sizes instead of requiring `TC_RTAB_SIZE`.
- [ ] `TCA_ACT_OPTIONS` emission always sets `NLA_F_NESTED`, which changes
      the attribute type when re-emitting kernel action dumps. Needs
      maintainer feedback on canonical emission behavior.
- [ ] `TcActionList` normalizes action slot numbers on emission, losing
      original slot values from kernel dumps. Needs maintainer feedback if
      byte-exact round-tripping is desired.
- [ ] Dump examples use a fixed 4 KiB receive buffer, parse past the received
      length, advance offsets without bounds checks, and panic on errors.
