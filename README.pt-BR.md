# KarasuFlow

**Seu desktop. Suas regras.**

Companheiro de desktop open source e modular: mascotes animados opcionais, perfis de trabalho, organização de janelas, automação local e IA opcional configurada pelo usuário. O Windows será a primeira plataforma. O básico deverá funcionar offline, sem anúncios, conta obrigatória ou servidor próprio.

**Estado atual: bootstrap em andamento / pré-alpha.** A [pré-release pública de teste 0.1.0 para Windows x64](https://github.com/luasuperior2/KarasuFlow/releases/tag/v0.1.0) inclui um instalador NSIS sem assinatura e um ZIP portátil. O Tauri avisa que builds Windows em host diferente são experimentais; abrir ou instalar no Windows ainda não foi testado.

| Módulo | Proposta |
|---|---|
| KarasuPet | Mascotes e animações |
| KarasuDesk | Organização e perfis de janelas |
| KarasuActions | Rotinas locais |
| KarasuAI | Provedores de IA e agentes do próprio usuário |
| KarasuPlugins | Extensões com permissões explícitas |
| KarasuStudio | Personalização de mascotes |

Quer contribuir? Consulte o [backlog](docs/BACKLOG.md), [roadmap](ROADMAP.md) e [guia de contribuição](CONTRIBUTING.md). Sugestões inéditas são bem-vindas. Proponha mudanças relevantes antes de implementar, respeite as regras de segurança e teste suas alterações.

## Desenvolvimento

O esqueleto inicial usa Tauri 2, Rust 1.92.0, Node 24.22.3, Vite e TypeScript. Na raiz do repositório:

```sh
npm ci
npm run tauri dev
```

A tela atual é um mapa do projeto: ainda não controla janelas, executa rotinas, exibe mascotes nem se conecta a provedores de IA. A inicialização e o instalador ainda precisam de smoke test em Windows. Veja o [SDD](sdd/README.md) e o [mapa de módulos](src/features/README.md).

[English README](README.md) · [SDD](sdd/README.md) · [Segurança](SECURITY.md)
