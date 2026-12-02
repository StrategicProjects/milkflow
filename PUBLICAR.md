# Publicar os pacotes `milkflow` (npm e PyPI) e o núcleo (crates.io)

Nada foi publicado. Este documento diz o que falta preencher, como construir e conferir cada
pacote localmente e como publicar — à mão ou pelo workflow `.github/workflows/release.yml`, que só
roda quando uma tag `v*` é enviada ao GitHub. Publicar é decisão do André.

| Pacote | Registro | Nome | Fonte | Como é construído |
|---|---|---|---|---|
| JavaScript/WASM | npm | `milkflow` | `crates/milk-wasm` (`js/` + `src/lib.rs`) | `crates/milk-wasm/build.sh` (wasm-pack, alvo `web`, + entradas próprias) |
| Python | PyPI | `milkflow` | `crates/milk-py` (`python/milkflow/` + `src/lib.rs`) | `maturin build --release` (abi3, Python ≥ 3.9) |
| Núcleo Rust | crates.io | **a decidir** (`milk` está ocupado) | `crates/milk` | `cargo publish` |

Os dois bindings dependem do núcleo **por caminho** (`milk = { path = "../milk" }`) e têm
`publish = false` no `Cargo.toml`: eles não vão para o crates.io. O sdist do PyPI leva o código do
núcleo dentro dele (o maturin copia as dependências por caminho) e o pacote npm leva o `.wasm`
compilado. Por isso **npm e PyPI não dependem de o núcleo estar no crates.io**; as três
publicações são independentes.

## 1. O que falta preencher

Nenhum nome, e-mail ou endereço de repositório foi posto nos metadados. Antes da primeira
publicação:

| Arquivo | Campo | Estado |
|---|---|---|
| `crates/milk-wasm/js/package.json` | `author`, `homepage`, `repository.url` | vazios (`""`) |
| `crates/milk-py/pyproject.toml` | `authors`, `[project.urls]` (`Homepage`, `Repository`, `Documentation`) | comentados |
| `crates/milk-wasm/Cargo.toml`, `crates/milk-py/Cargo.toml` | `authors`, `repository`, `homepage` | comentados (crates não publicados; só informativo) |
| `crates/milk/Cargo.toml` (núcleo) | `name`, `authors`, `repository`, `homepage`, `documentation`, `readme`, `keywords`, `categories` | ver seção 5 |
| `LICENSE-MIT` | linha de copyright | o texto MIT copiado não tem linha `Copyright (c) …`; acrescente se quiser (ex.: `Copyright (c) 2026 <titular>`) |
| Nome (decisão D1 do plano) | `milkflow` é nome de trabalho | confirmar antes: renomear depois de publicado é caro |

Também conferir: a nota "experimental" dos READMEs (`crates/milk-wasm/js/README.md`,
`crates/milk-py/README.md`), que viram a página do pacote no npm e no PyPI.

## 2. Versões

A versão aparece em três lugares, que têm de ser iguais à tag (o job `versions` do workflow
confere):

- `crates/milk-wasm/Cargo.toml` → `version = "0.1.0"` (é o que `version()` devolve em JS);
- `crates/milk-wasm/js/package.json` → `"version": "0.1.0"` (o `build.sh` confere contra o Cargo.toml);
- `crates/milk-py/Cargo.toml` → `version = "0.1.0"` (o `pyproject.toml` lê daqui: `dynamic = ["version"]`;
  é o `milkflow.__version__`).

O núcleo está em `0.0.1` (`[workspace.package]`); ver seção 5.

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

## 5. crates.io: o núcleo precisa de outro nome

`milk` está ocupado no crates.io. Para publicar o núcleo:

1. **Nome do pacote**: em `crates/milk/Cargo.toml`, `name = "milkflow"` (livre em 2026-12-01,
   conferir de novo). Duas opções para o nome da biblioteca no código:
   - manter `[lib] name = "milk"`: nada muda no código, mas quem depender de `milkflow` escreve
     `use milk::…`, o que confunde; ou
   - deixar a biblioteca virar `milkflow` (o padrão) e, nos crates do workspace, renomear na
     dependência para não tocar no código: `milk = { package = "milkflow", path = "../milk", version = "0.1.0" }`
     em `milk-cli`, `milk-wasm` e `milk-py` (e em `crates/milk-exact`). Recomendado.
2. **Versão**: subir `[workspace.package] version` de `0.0.1` para `0.1.0` (ou dar ao núcleo
   versão própria). O `FlowSpec` declara `"version": "0.1"` à parte.
3. **Dependências por caminho**: o `cargo publish` recusa dependência só com `path`. Os bindings
   continuam `publish = false` e podem ficar só com `path`; mas se a linha de comando for
   publicada (por exemplo como `milkflow-cli`, binário `milk`), a dependência dela precisa de
   `version = "0.1.0"` além do `path`, e o núcleo tem de ser publicado **antes**. Ordem: núcleo →
   linha de comando.
4. **Metadados** do núcleo: `description` já existe; faltam `repository`, `homepage` ou
   `documentation`, `readme`, `keywords`, `categories` e `authors` (opcional). Os testes de ouro e
   as referências dos bindings (`tests/golden`, `tests/bindings`, ~150 kB) entram no pacote; para
   deixá-los de fora, `exclude = ["tests/golden", "tests/bindings"]` (os testes deixam de rodar a
   partir do `.crate`, o que é comum).
5. Conferir e publicar:

```sh
cargo publish -p milkflow --dry-run
cargo login            # token do crates.io
cargo publish -p milkflow
```

O crates.io também tem *trusted publishing* (ação `rust-lang/crates-io-auth-action`), configurável
depois da primeira versão; não está no workflow porque o nome ainda não foi decidido.

## 6. O que não foi verificado

- O workflow nunca rodou (só passou no `actionlint`). As rodas de Linux, Windows e macOS x86-64 e o
  sdist instalado a partir do zero não foram construídos nem testados nesta máquina.
- A igualdade byte a byte foi verificada em macOS ARM64: nativo × WASM (Node 24) × Python (3.9,
  3.12 e 3.14). Em x86-64 e Windows ela só será conferida quando o job `rust` e o `test-wheels`
  rodarem.
- O pacote npm foi testado em Node 24, num Chromium sem cabeça (exemplo `examples/browser.html`) e
  num build de produção do Vite 8 sem configuração; webpack, Parcel, Deno e Bun não foram testados.
