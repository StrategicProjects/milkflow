# Publicar os pacotes `milkflow` (npm e PyPI) e o núcleo (crates.io)

A 0.1.0 foi publicada em 2026-12-02 (crates.io, PyPI, npm; Release do GitHub em 2026-12-03). Este
documento diz como construir e conferir cada pacote localmente e como publicar — à mão ou pelo workflow `.github/workflows/release.yml`, que só
roda quando uma tag `v*` é enviada ao GitHub. Publicar é decisão do André.

| Pacote | Registro | Nome | Fonte | Como é construído |
|---|---|---|---|---|
| JavaScript/WASM | npm | `milkflow` | `crates/milk-wasm` (`js/` + `src/lib.rs`) | `crates/milk-wasm/build.sh` (wasm-pack, alvo `web`, + entradas próprias) |
| Python | PyPI | `milkflow` | `crates/milk-py` (`python/milkflow/` + `src/lib.rs`) | `maturin build --release` (abi3, Python ≥ 3.9) |
| Núcleo Rust | crates.io | `milkflow` | `crates/milk` | `cargo publish -p milkflow` |
| Linha de comando | crates.io | `milkflow-cli` (binário `milkflow`) | `crates/milk-cli` | `cargo publish -p milkflow-cli`, depois do núcleo |

Os dois bindings dependem do núcleo **por caminho** (`milk = { path = "../milk" }`) e têm
`publish = false` no `Cargo.toml`: eles não vão para o crates.io. O sdist do PyPI leva o código do
núcleo dentro dele (o maturin copia as dependências por caminho) e o pacote npm leva o `.wasm`
compilado. Por isso **npm e PyPI não dependem de o núcleo estar no crates.io**; as três
publicações são independentes.

## 1. Estado dos metadados (2026-12-02)

Preenchidos: autor (`André Leite <leite@castlab.org>`), repositório
(`https://github.com/StrategicProjects/milkflow`) e página
(`https://strategicprojects.github.io/milkflow/`) no workspace, no `pyproject.toml` e no
`package.json`; `readme`, `keywords` e `categories` nos dois crates publicáveis. Os nomes
`milkflow` (crates.io, PyPI, npm) e `milkflow-cli` (crates.io) estavam livres nesta data.

O `LICENSE-MIT` leva `Copyright (c) 2026 André Leite` (nas três cópias: raiz, `crates/milk-py`,
`crates/milk-wasm/js`). Ainda a decidir: a nota "experimental" dos READMEs dos pacotes, que viram
a página no npm e no PyPI.

Para a primeira publicação:

- **PyPI**: cadastrar um *pending publisher* em pypi.org (projeto `milkflow`, dono
  `StrategicProjects`, repositório `milkflow`, workflow `release.yml`, ambiente `pypi`).
- **npm**: a primeira versão sai à mão (`npm publish --access public crates/milk-wasm/pkg/milkflow-0.1.0.tgz`,
  depois de `crates/milk-wasm/build.sh --test`); depois configure o *trusted publisher* do pacote
  (mesmo repositório e workflow, ambiente `npm`). O workflow pula a publicação de uma versão que
  já está no registro.
- **Zenodo**: o DOI nasce de uma *Release* do GitHub (uma tag só não basta); os metadados vêm de
  `.zenodo.json` e `CITATION.cff`.

## 2. Versões

A versão aparece em três lugares, que têm de ser iguais à tag (o job `versions` do workflow
confere):

- `crates/milk-wasm/Cargo.toml` → `version = "0.1.0"` (é o que `version()` devolve em JS);
- `crates/milk-wasm/js/package.json` → `"version": "0.1.0"` (o `build.sh` confere contra o Cargo.toml);
- `crates/milk-py/Cargo.toml` → `version = "0.1.0"` (o `pyproject.toml` lê daqui: `dynamic = ["version"]`;
  é o `milkflow.__version__`).

O núcleo e a linha de comando usam a versão do workspace (`[workspace.package]`, `0.1.0`), que o
job `versions` também confere.

## 3. Construir e conferir localmente (sem publicar)

Sempre com `CARGO_TARGET_DIR` apontando para o `target/` do workspace.

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# npm: gera crates/milk-wasm/pkg/milkflow-0.1.0.tgz e roda os testes de Node e de tipos
# com o pacote instalado a partir do .tgz.
crates/milk-wasm/build.sh --test
npm publish --dry-run crates/milk-wasm/pkg/milkflow-0.1.0.tgz   # mostra o que iria, não envia

# PyPI: roda e sdist em target/wheels/
cd crates/milk-py
uv venv .venv && source .venv/bin/activate && uv pip install pytest pandas
maturin develop --release && python -m pytest
maturin build --release && maturin sdist
```

Se as referências nativas mudarem de propósito (mudança do núcleo), regrave-as e leia o diff:
`MILK_BLESS=1 cargo test -p milkflow --test bindings` (arquivos `crates/milk/tests/bindings/*.out.json`).
Os testes de JS e de Python comparam byte a byte com esses arquivos.

## 4. Publicar pelo GitHub Actions (recomendado)

O workflow `.github/workflows/release.yml` roda só em `push` de tag `v*`:

1. `versions`: a tag é igual às três versões.
2. `rust`: `cargo test --workspace --release` e clippy em Linux x86-64, Linux ARM64, macOS ARM64 e
   Windows x86-64 — é aqui que as referências nativas (escritas em macOS ARM64) são conferidas nas
   outras plataformas.
3. Rodas (tabela abaixo) e sdist com `PyO3/maturin-action`; `test-wheels` instala a roda de cada
   plataforma (Python 3.9 e 3.13, nunca de um índice) e roda o pytest, com a igualdade byte a byte.
4. `npm`: instala wasm-pack 0.15.0, roda `crates/milk-wasm/build.sh --test`, guarda o `.tgz`.
5. `publish-pypi` e `publish-npm`: só depois de todos os anteriores, nos *environments* `pypi` e
   `npm` do GitHub, com *trusted publishing* (OIDC; nenhum token guardado).

Matriz de rodas Python (uma roda `cp39-abi3` por plataforma serve todo CPython ≥ 3.9):

| Sistema | Arquitetura | Etiqueta | Job | Testada no CI |
|---|---|---|---|---|
| Linux glibc | x86-64 | `manylinux2014_x86_64` (glibc ≥ 2.17) | `wheels-linux` | sim |
| Linux glibc | aarch64 | `manylinux2014_aarch64` | `wheels-linux` (compilação cruzada) | sim (`ubuntu-24.04-arm`) |
| Linux musl (Alpine) | x86-64 | `musllinux_1_2_x86_64` | `wheels-linux` | não |
| Linux musl (Alpine) | aarch64 | `musllinux_1_2_aarch64` | `wheels-linux` | não |
| macOS | x86-64 | `macosx_10_12_x86_64` | `wheels-macos` (cruzada no runner ARM) | não |
| macOS | arm64 | `macosx_11_0_arm64` | `wheels-macos` | sim |
| Windows | x86-64 | `win_amd64` | `wheels-windows` | sim |
| Windows | arm64 | `win_arm64` | `wheels-windows` (`windows-11-arm`) | não |
| qualquer | — | sdist (`.tar.gz`, compila com Rust ≥ 1.85) | `sdist` | não |

Configuração única, antes da primeira tag:

1. Preencher a seção 1 e fazer o commit.
2. **GitHub**: criar os environments `pypi` e `npm` (Settings → Environments), cada um com
   *Required reviewers* = o dono, para que a publicação espere aprovação manual mesmo com a tag
   enviada. Os runners `ubuntu-24.04-arm` e `windows-11-arm` são gratuitos só em repositório
   público; num privado, tire-os das matrizes.
3. **PyPI**: em pypi.org → *Your projects* → *Publishing* → *Add a new pending publisher*: projeto
   `milkflow`, dono/repositório do GitHub, workflow `release.yml`, environment `pypi`. (Para
   testar antes, o mesmo no test.pypi.org e, no job, `repository-url: https://test.pypi.org/legacy/`.)
4. **npm**: o *trusted publisher* do npm se configura na página de um pacote que já existe. Para a
   primeira versão há duas saídas: (a) publicar a 0.1.0 à mão (seção 4.1) e depois, em
   npmjs.com → `milkflow` → *Settings* → *Trusted publishing*, cadastrar o repositório e o
   workflow `release.yml`; ou (b) criar um token granular (só publicação, só `milkflow`), guardar
   como segredo `NPM_TOKEN` no environment `npm` e descomentar o bloco `env` do passo
   `npm publish`. Depois de configurado o *trusted publisher*, apague o segredo.

Publicar:

```sh
git tag v0.1.0
git push origin v0.1.0      # dispara o workflow; aprovar os dois environments quando pedirem
```

Se algo falhar depois de publicado num registro e não no outro, não reutilize a versão: npm e PyPI
não aceitam reenviar o mesmo número. Corrija e publique `0.1.1`.

### 4.1 À mão (alternativa)

npm (a partir do `.tgz` testado; pede 2FA):

```sh
crates/milk-wasm/build.sh --test
npm login
npm publish --access public crates/milk-wasm/pkg/milkflow-0.1.0.tgz
```

PyPI: à mão só dá para enviar as rodas da máquina local (macOS ARM64) e o sdist; as das outras
plataformas saem do CI (baixe os artefatos do workflow). Com um token do PyPI:

```sh
cd crates/milk-py && maturin build --release && maturin sdist
uv publish ../../target/wheels/*      # ou: twine upload ../../target/wheels/*
```

Publicar só o sdist e a roda de macOS faria `pip install milkflow` compilar Rust nas outras
plataformas: evite.

## 5. crates.io

O núcleo é o crate `milkflow` e a linha de comando o `milkflow-cli` (binário `milkflow`), que
depende do núcleo por caminho **e** versão. A ordem é núcleo, depois linha de comando; os bindings
(`milk-wasm`, `milk-py`) têm `publish = false`.

```sh
cargo publish -p milkflow --dry-run     # passou em 2026-12-02
cargo login                             # token do crates.io
cargo publish -p milkflow
cargo publish -p milkflow-cli           # só depois de o núcleo estar no índice
```

O `--dry-run` da linha de comando só passa depois de o núcleo estar publicado. Os testes de ouro e
as referências dos bindings (`tests/golden`, `tests/bindings`) entram no pacote do núcleo. O
crates.io também tem *trusted publishing* (ação `rust-lang/crates-io-auth-action`), configurável
depois da primeira versão.

## 6. O que não foi verificado

- O workflow nunca rodou (só passou no `actionlint`). As rodas de Linux, Windows e macOS x86-64 e o
  sdist instalado a partir do zero não foram construídos nem testados nesta máquina.
- A igualdade byte a byte foi verificada em macOS ARM64: nativo × WASM (Node 24) × Python (3.9,
  3.12 e 3.14). Em x86-64 e Windows ela só será conferida quando o job `rust` e o `test-wheels`
  rodarem.
- O pacote npm foi testado em Node 24, num Chromium sem cabeça (exemplo `examples/browser.html`) e
  num build de produção do Vite 8 sem configuração; webpack, Parcel, Deno e Bun não foram testados.
