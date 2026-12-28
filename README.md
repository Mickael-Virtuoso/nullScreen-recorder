# nullScreen Recorder

Gravador de tela leve, pensado primeiro para Android e para quem joga no celular.

A ideia: gravar sem pesar no jogo, sem marca d'água e sem transformar o momento em um arquivo gigante. O diferencial planejado é o **replay buffer** — salvar apenas os últimos 30 ou 60 segundos quando algo acontecer.

## Estado

Projeto em fase inicial. O foco atual é validar o MVP no Android antes de pensar em Windows, Linux e macOS.

## MVP planejado

- Captura de tela no Android com MediaProjection
- Serviço em primeiro plano durante a gravação
- Áudio interno e microfone
- 720p/1080p a 30/60 fps, conforme o aparelho
- Pausar e retomar
- Salvar em MP4
- Botão flutuante discreto

## Depois do MVP

- Replay buffer de 30/60 segundos
- Faixas separadas de áudio interno e microfone
- Corte rápido do clip antes de compartilhar
- Exportação vertical para redes sociais
- Versões desktop reaproveitando o núcleo

## Arquitetura

- `apps/android/`: aplicativo Android em Kotlin, responsável por permissões, captura nativa e interface.
- `apps/desktop/`: aplicativo desktop futuro para Windows, Linux e macOS.
- `packages/core/`: núcleo compartilhado em Rust para regras de gravação, buffer e organização dos arquivos.
- `docs/`: decisões técnicas e roadmap.

Detalhes em [docs/arquitetura.md](docs/arquitetura.md) e [docs/roadmap.md](docs/roadmap.md).

## Licença

GPL-3.0-or-later. Veja [LICENSE](LICENSE).

Quem distribuir uma versão modificada precisa disponibilizar o código-fonte correspondente sob a mesma licença.
