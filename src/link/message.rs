// SPDX-License-Identifier: MIT
use std::cell::Cell;

use netlink_packet_core::{
    DecodeError, EmitWriter, Emitable, EncodeError, ErrorContext, Parseable,
    ParseableParametrized,
};

use crate::link::{header::LINK_HEADER_LEN, LinkAttribute, LinkHeader};

const MAX_LINK_MESSAGE_PARSE_DEPTH: usize = 16;

thread_local! {
    static LINK_MESSAGE_PARSE_DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct LinkMessageParseGuard;

impl LinkMessageParseGuard {
    fn enter() -> Result<Self, DecodeError> {
        LINK_MESSAGE_PARSE_DEPTH.with(|depth| {
            let current = depth.get();
            if current >= MAX_LINK_MESSAGE_PARSE_DEPTH {
                return Err(format!(
                    "link message nesting depth exceeds \
                     {MAX_LINK_MESSAGE_PARSE_DEPTH}"
                )
                .into());
            }
            depth.set(current + 1);
            Ok(Self)
        })
    }
}

impl Drop for LinkMessageParseGuard {
    fn drop(&mut self) {
        LINK_MESSAGE_PARSE_DEPTH.with(|depth| {
            depth.set(depth.get().saturating_sub(1));
        });
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
#[non_exhaustive]
pub struct LinkMessage {
    pub header: LinkHeader,
    pub attributes: Vec<LinkAttribute>,
}

impl Emitable for LinkMessage {
    fn emit_value(&self, out: &mut EmitWriter<'_>) -> Result<(), EncodeError> {
        self.header.emit_nested(out)?;
        self.attributes.emit_nested(out)?;
        Ok(())
    }
}

impl Parseable<[u8]> for LinkMessage {
    fn parse(buf: &[u8]) -> Result<Self, DecodeError> {
        let _guard = LinkMessageParseGuard::enter()?;
        let header = LinkHeader::parse(buf)
            .context("failed to parse link message header")?;
        let interface_family = header.interface_family;
        let attributes = Vec::<LinkAttribute>::parse_with_param(
            &buf[LINK_HEADER_LEN..],
            interface_family,
        )
        .context("failed to parse link message NLAs")?;
        Ok(LinkMessage { header, attributes })
    }
}
