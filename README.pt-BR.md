# KarasuFlow

**Seu desktop. Suas regras.**

Companheiro de desktop open source e modular: mascotes animados opcionais, perfis de trabalho, organização de janelas, automação local e IA opcional configurada pelo usuário. O Windows será a primeira plataforma. O básico deverá funcionar offline, sem anúncios, conta obrigatória ou servidor próprio.

**Estado atual: pré-alpha.** O núcleo em Rust (independente de plataforma) e uma ferramenta de linha de comando que valida arquivos já compilam e passam nos testes. Ainda não existe aplicativo de desktop nem instalador validado.

| Módulo | Proposta |
|---|---|
| KarasuPet | Mascotes e animações |
| KarasuDesk | Organização e perfis de janelas |
| KarasuActions | Rotinas locais |
| KarasuAI | Provedores de IA e agentes do próprio usuário |
| KarasuPlugins | Extensões com permissões explícitas |
| KarasuStudio | Personalização de mascotes |

Quer contribuir? Comece pela lista de [primeiras tarefas](docs/GOOD_FIRST_ISSUES.md) ou consulte o [backlog](docs/BACKLOG.md), [roadmap](ROADMAP.md) e [guia de contribuição](CONTRIBUTING.md). Sugestões inéditas são bem-vindas. Proponha mudanças relevantes antes de implementar, respeite as regras de segurança e teste suas alterações.

[English README](README.md) · [SDD](sdd/README.md) · [Segurança](SECURITY.md)

## Desenvolvimento
Instale o Rust pelo [rustup](https://rustup.rs); a versão fixada se instala sozinha.

```
cargo test --workspace
cargo run -p karasuflow-cli -- pet examples/pets/karasu-crow
```
