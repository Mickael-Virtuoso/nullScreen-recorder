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

## Configuração

Este é um projeto Gradle/Kotlin independente dentro do monorepo. Abra esta pasta (`apps/android/`) no Android Studio.

- Android Gradle Plugin 9.5.3
- Kotlin 2.5.0
- Gradle 9.8.1
- Jetpack Compose com Material 3
- `minSdk 29`, para captura de áudio interno com MediaProjection
- `compileSdk 37.1` e `targetSdk 37`
- Java/Kotlin JVM 17

O `gradle-wrapper.jar` e os scripts `gradlew`/`gradlew.bat` ainda precisam ser gerados pelo Android Studio ou com `gradle wrapper --gradle-version 9.8.1`, porque são arquivos do Gradle e o jar é binário.
