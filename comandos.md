# Instalação Linux

A maneira oficial e recomendada de instalar o Rust no Linux é através do rustup.

O rustup é uma ferramenta de linha de comando que gere as versões do Rust e as ferramentas associadas. Evite instalar via apt (o gerenciador de pacotes padrão do Ubuntu), pois a versão lá costuma estar desatualizada.

Aqui está o passo a passo completo para uma instalação limpa e funcional:

## Passo 1: Instalar as Dependências

Antes de baixar o Rust, o seu sistema precisa de um "linker" (ligador) C, que é usado pelo Rust para compilar os programas. No Ubuntu, instalamos o pacote build-essential.

Abra o seu terminal e execute:
    sudo apt update
    sudo apt install curl build-essential gcc make -y

## Passo 2: Baixar e Instalar o Rust (via Rustup)

Execute o comando oficial de instalação. Este script baixa o rustup e configura o ambiente para si.

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

Durante a instalação: O terminal irá mostrar algumas informações e perguntar como deseja proceder.

    Digite 1 e pressione Enter para prosseguir com a instalação padrão (default).

## Passo 3: Configurar o Ambiente (PATH)

Após a instalação terminar, o instalador avisará que as alterações só farão efeito numa nova sessão de terminal. Para aplicar as mudanças imediatamente sem fechar a janela, execute:
    source "$HOME/.cargo/env"

## Passo 4: Verificar a Instalação

Para garantir que tudo funcionou, verifique a versão do compilador (rustc) e do gerenciador de pacotes (cargo):
    rustc --version
    cargo --version

## Entendendo o Ecossistema Rust

Ao instalar via rustup, você não instalou apenas a linguagem, mas sim um conjunto completo de ferramentas.

Rustup: É o gestor. Use-o para atualizar o Rust (rustup update) ou trocar de versão.

Rustc: É o compilador que transforma o seu código em binário.

Cargo: É o gerenciador de pacotes e sistema de build. É a ferramenta que você usará 99% do tempo para criar projetos, baixar dependências e compilar.

## Comandos Úteis de Manutenção

Para atualizar o Rust: Sempre que sair uma nova versão estável, basta rodar:
    rustup update

Para desinstalar: Se precisar remover tudo do seu sistema:
    rustup self uninstall

## Comandos Cargo

cargo build: faz o build do código.
cargo run: roda as instruções do código desenvolvido.
cargo fmt: formata todo projeto.
cargo install cargo-watch: instalar para que o cargo-watch detecte e atualize no terminal as informações de alteração de código.
cargo watch -x run: roda o projeto e atualiza as informações, em modo de espera.
