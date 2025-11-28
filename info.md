# Informações Gerais do Rust

## RAII

RAII é um acrônimo para Resource Acquisition Is Initialization (Aquisição de Recurso é Inicialização).

Embora o nome seja um pouco confuso (herança do C++), o conceito é fundamental no Rust. É o mecanismo que garante que você nunca se esqueça de libertar a memória, fechar um ficheiro ou desbloquear uma thread.

Em termos simples: O tempo de vida de um recurso (memória, arquivo, conexão) está preso ao tempo de vida da variável que o possui.

Aqui está como funciona na prática dentro do Rust:

## 1. O Ciclo de Vida do RAII

O RAII no Rust segue uma regra de ouro baseada em Escopo:

Aquisição (Nasce): Quando você cria um objeto (inicializa uma variável), o recurso (memória, acesso a arquivo, etc.) é alocado.

Uso (Vive): Você usa o recurso enquanto a variável é válida.

Libertação (Morre): Assim que a variável sai do escopo (geralmente quando chega na chave de fechamento }), o recurso é automaticamente libertado.

Você não precisa chamar free(), close() ou delete. O Rust faz isso por você.
