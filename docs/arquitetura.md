# Arquitetura inicial

## Decisão principal

Começar pelo Android. Nada de abstração multiplataforma antes de o gravador funcionar bem em um aparelho real.

## Estrutura do monorepo

```text
apps/
  android/      aplicativo Android
  desktop/      aplicativo desktop futuro
packages/
  core/         núcleo Rust compartilhado
docs/           decisões e roadmap
```

## Camadas

### `apps/android` (Kotlin)

Responsável pelo que só o Android pode fazer:

- Pedir autorização de captura com MediaProjection
- Manter a gravação em um serviço em primeiro plano
- Capturar áudio interno e microfone
- Usar os codificadores de hardware do aparelho
- Exibir controles e o botão flutuante
- Salvar o vídeo na galeria/armazenamento do usuário

### `packages/core` (Rust)

Responsável pelas regras que poderão ser reaproveitadas depois:

- Estado da gravação
- Configurações e presets de qualidade
- Buffer circular do replay
- Organização e metadados dos clips
- Regras de corte e exportação

A captura e a codificação continuam nativas em cada sistema. Rust não substitui MediaProjection, MediaCodec ou as APIs equivalentes do desktop.

## Fluxo do MVP

1. Usuário escolhe qualidade e fontes de áudio.
2. Android pede a autorização de captura.
3. Serviço em primeiro plano inicia a sessão.
4. Tela e áudio são codificados usando hardware quando disponível.
5. Ao parar, o MP4 é finalizado e salvo.

## Cuidados

- Não gravar sem indicação visível ao usuário.
- Tratar rotação de tela e mudança de resolução.
- Encerrar a sessão com segurança se o sistema revogar a captura.
- Testar em aparelho fraco, não só em emulador.
- Medir impacto em fps, temperatura e bateria durante jogos.
