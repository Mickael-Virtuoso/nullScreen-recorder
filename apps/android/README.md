# nullScreen para Android

Aplicativo Android do nullScreen, em Kotlin.

Responsabilidades desta pasta:

- Interface do aplicativo
- Autorização de captura com MediaProjection
- Serviço em primeiro plano durante a gravação
- Captura de áudio interno e microfone
- Codificação usando o hardware do aparelho
- Botão flutuante e controles de gravação
- Salvamento dos vídeos e clips

As regras compartilhadas ficam em [`packages/core`](../../packages/core). A captura e a codificação continuam nativas do Android.
