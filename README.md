# xmip-core-identify-contract

Identify by contract: the Contract the content is bound to, presented as a detected claim that names no Party. A technology of [xmip-core-identify](https://github.com/xmip-io/xmip-core-identify).

A binding is a statement about how the content is built, and anyone who can
build it so can produce the binding, so the claim is the Contract's
name and never a Party. Who the content is from is what its sender proved;
where a Contract is agreed with a Party, `xmip-core-authorize-contract`
compares that Party with the one the sender proved and refuses another
(the owner, 2026-11-10; ADR-0019, amendment 2026-11-11).

## Verification

`cargo test`: two tests — the bound Contract is a detected claim naming no
Party; a Contract with no name is an error. The included workflow is
manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
