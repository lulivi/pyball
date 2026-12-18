# La suite de contrato vive en los tests de integración del núcleo

🇬🇧 [English](0003-contract-suite-in-core.md) | 🇪🇸 Español

La suite de contrato es `core/tests/contract/`, un test de integración del crate `pyball`,
y ya no un crate propio. El [ADR 0001](0001-rust-core-behind-contract-suite.es.md) la
separaba para que una misma suite comprobara tanto el núcleo de Python como el de Rust.
El núcleo de Python ya no existe y ningún otro núcleo implementa `/api/v1`, así que ese
motivo desapareció con él.

La suite sigue siendo de caja negra: arranca el binario del crate, `CARGO_BIN_EXE_pyball`,
y solo llega a él por HTTP y a través de `data/`, nunca por `pyball::`. `cargo test` en
`core/` la ejecuta con el resto de tests del núcleo, así que `make core`, el job `core` de
CI y `cargo llvm-cov` la incluyen, y la cobertura del núcleo cuenta el código al que
llega.

## Opciones consideradas

- **Mantener `contract/` como crate propio.** Necesita su propio target, su propio
  `Cargo.lock` y su propio job de CI, y medir con ella la cobertura del núcleo obliga a
  compilar a mano un binario instrumentado y apuntar la suite hacia él.
