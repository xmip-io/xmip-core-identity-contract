# xmip-core-identity-contract

Identity by Contract. A technology of
[xmip-core-identity](https://github.com/xmip-io/xmip-core-identity), each of
whose acts is a feature: `identify` and `authorize`.

## Identify

Identify by contract: the Contract the content is bound to, presented as a detected claim that names no Party.

A binding is a statement about how the content is built, and anyone who can
build it so can produce the binding, so the claim is the Contract's
name and never a Party. Who the content is from is what its sender proved;
where a Contract is agreed with a Party, `xmip-core-identity-contract`
compares that Party with the one the sender proved and refuses another
(the owner, 2026-11-10; ADR-0019, amendment 2026-11-11).

## Authorize

Contract authorization: whether this identity may present content under this Contract, from a list of what each Party or identity is permitted and the Party each agreed Contract is agreed with; a message-layer policy.

The identity judged is the one the sender proved: the message identity
where it was proven or vouched for, otherwise the transport identity —
`context`'s `IdentityFacts::subject`, the one rule. A name the content
merely claims, an ISA06, is never the one judged. The authorization gate
asks this policy wherever the attempt names a Contract, whether or not the
content proved an identity of its own. A Contract agreed with a Party
(`Contract::agreed`) is that Party's: content bound to it from an identity
that proved to be another Party, or none, is denied before any permission
is read, here and nowhere else (the owner, 2026-11-10; ADR-0019, amendment
2026-11-11). No node links this policy yet.

## Verification

`cargo test`: two tests — the bound Contract is a detected claim naming no
Party; a Contract with no name is an error. The included workflow is
manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
