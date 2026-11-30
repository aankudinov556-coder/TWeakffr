# FluffOS Tuner

## Производительность

Отзывчивость системы, файловая система, память и фоновые службы.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `performance.menu_show_delay` | **Мгновенные меню**<br>Убирает задержку 400 мс перед раскрытием вложенных меню. | Безопасно | Explorer | `HKCU\Control Panel\Desktop → MenuShowDelay = REG_SZ "0"` |
| `performance.startup_delay` | **Без задержки автозагрузки**<br>Программы из автозагрузки стартуют сразу, а не через ~10 секунд после входа. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize → StartupDelayInMSec = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize → WaitForIdleState = REG_DWORD 0x00000000 (0)` |
| `performance.priority_separation` | **Приоритет активного окна**<br>Короткие кванты и тройной буст процессорного времени для окна на переднем плане (Win32PrioritySeparation = 0x26). | Безопасно | None | `HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl → Win32PrioritySeparation = REG_DWORD 0x00000026 (38)` |
| `performance.reduce_animations` | **Меньше анимаций**<br>Отключает анимацию окон, панели задач и Aero Peek. Интерфейс ощущается резче. | Безопасно | Explorer | `HKCU\Control Panel\Desktop\WindowMetrics → MinAnimate = REG_SZ "0"`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → TaskbarAnimations = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\DWM → EnableAeroPeek = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects → VisualFXSetting = REG_DWORD 0x00000003 (3)` |
| `performance.fast_startup_off` | **Отключить быстрый запуск**<br>Каждое выключение становится полноценным: меньше глюков драйверов и обновлений. | Безопасно | None | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power → HiberbootEnabled = REG_DWORD 0x00000000 (0)` |
| `performance.hibernation_off` | **Отключить гибернацию**<br>Удаляет hiberfil.sys (освобождает несколько ГБ). Гибернация и быстрый запуск станут недоступны. | Умеренно | None | `powercfg.exe /hibernate off` |
| `performance.paging_executive` | **Ядро всегда в RAM**<br>Запрещает выгружать драйверы и ядро в файл подкачки. Имеет смысл при 16 ГБ RAM и больше. | Умеренно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management → DisablePagingExecutive = REG_DWORD 0x00000001 (1)` |
| `performance.ntfs_last_access` | **NTFS: без меток последнего доступа**<br>NTFS не обновляет время доступа при каждом чтении файла — меньше лишних записей на диск. | Безопасно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem → NtfsDisableLastAccessUpdate = REG_DWORD 0x80000001 (2147483649)` |
| `performance.ntfs_8dot3` | **NTFS: без коротких имён 8.3**<br>Отключает создание DOS-имён для новых файлов. Ускоряет работу с большими папками. | Безопасно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem → NtfsDisable8dot3NameCreation = REG_DWORD 0x00000001 (1)` |
| `performance.memory_compression_off` | **Отключить сжатие памяти**<br>Экономит процессорное время на ПК с большим объёмом RAM (32 ГБ+). При малом объёме памяти не включай. | Умеренно | Reboot | `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Disable-MMAgent -MemoryCompression"` |
| `performance.sysmain_off` | **Отключить SysMain (Superfetch)**<br>Убирает фоновую предзагрузку программ. На SSD почти не влияет на скорость запуска, зато снижает фоновую нагрузку. | Умеренно | None | `service SysMain → Disabled` |
| `performance.search_indexing_off` | **Отключить индексирование поиска**<br>Служба Windows Search перестаёт индексировать диски. Поиск в «Пуске» по файлам станет медленнее. | Умеренно | None | `service WSearch → Disabled` |
| `performance.background_apps_off` | **Запретить фоновые приложения**<br>Приложения из Store не работают в фоне. Уведомления от них могут перестать приходить. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy → LetAppsRunInBackground = REG_DWORD 0x00000002 (2)` |
| `performance.fast_shutdown` | **Быстрое завершение служб**<br>Службам даётся 2 секунды вместо 5 на остановку при выключении ПК. | Безопасно | None | `HKLM\SYSTEM\CurrentControlSet\Control → WaitToKillServiceTimeout = REG_SZ "2000"` |
| `performance.auto_end_tasks` | **Автозакрытие зависших программ**<br>При выключении зависшие программы закрываются автоматически. Несохранённые данные в них будут потеряны. | Умеренно | None | `HKCU\Control Panel\Desktop → AutoEndTasks = REG_SZ "1"`<br>`HKCU\Control Panel\Desktop → HungAppTimeout = REG_SZ "2000"`<br>`HKCU\Control Panel\Desktop → WaitToKillAppTimeout = REG_SZ "2000"` |

## Игры

Игровой режим, приоритеты, мышь без акселерации и низкие задержки.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `gaming.game_mode` | **Игровой режим**<br>Включает Game Mode: Windows отдаёт игре приоритет и откладывает фоновые задачи. | Безопасно | None | `HKCU\Software\Microsoft\GameBar → AutoGameModeEnabled = REG_DWORD 0x00000001 (1)`<br>`HKCU\Software\Microsoft\GameBar → AllowAutoGameMode = REG_DWORD 0x00000001 (1)` |
| `gaming.game_dvr_off` | **Отключить Game DVR**<br>Фоновая запись игрового процесса больше не тратит ресурсы GPU и диска. | Безопасно | None | `HKCU\System\GameConfigStore → GameDVR_Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR → AppCaptureEnabled = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\GameDVR → AllowGameDVR = REG_DWORD 0x00000000 (0)` |
| `gaming.gamebar_tips_off` | **Game Bar без подсказок**<br>Убирает стартовую панель Game Bar и открытие по кнопке Xbox на геймпаде. | Безопасно | None | `HKCU\Software\Microsoft\GameBar → ShowStartupPanel = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\GameBar → UseNexusForGameBarEnabled = REG_DWORD 0x00000000 (0)` |
| `gaming.hags` | **Аппаратное планирование GPU**<br>Включает HAGS: видеокарта сама управляет своей памятью. Снижает задержки на современных GPU. | Умеренно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers → HwSchMode = REG_DWORD 0x00000002 (2)` |
| `gaming.mmcss_games` | **Приоритет игр в MMCSS**<br>Высокий приоритет процессора и ввода-вывода для игр, меньше резерва для фоновых задач. | Безопасно | Reboot | `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games → Priority = REG_DWORD 0x00000006 (6)`<br>`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games → Scheduling Category = REG_SZ "High"`<br>`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games → SFIO Priority = REG_SZ "High"`<br>`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile → SystemResponsiveness = REG_DWORD 0x0000000A (10)` |
| `gaming.mouse_accel_off` | **Мышь без акселерации**<br>Отключает «Повышенную точность указателя»: движение курсора линейно, как нужно для прицеливания. | Безопасно | Explorer | `HKCU\Control Panel\Mouse → MouseSpeed = REG_SZ "0"`<br>`HKCU\Control Panel\Mouse → MouseThreshold1 = REG_SZ "0"`<br>`HKCU\Control Panel\Mouse → MouseThreshold2 = REG_SZ "0"` |
| `gaming.sticky_keys_off` | **Без залипания клавиш**<br>Окно залипания/фильтрации клавиш больше не всплывает от многократного Shift посреди игры. | Безопасно | Explorer | `HKCU\Control Panel\Accessibility\StickyKeys → Flags = REG_SZ "506"`<br>`HKCU\Control Panel\Accessibility\Keyboard Response → Flags = REG_SZ "122"`<br>`HKCU\Control Panel\Accessibility\ToggleKeys → Flags = REG_SZ "58"` |
| `gaming.fse_off` | **Отключить оптимизацию полноэкранного режима**<br>Игры в эксклюзивном полноэкранном режиме работают по-старому. Помогает в некоторых старых играх. | Умеренно | None | `HKCU\System\GameConfigStore → GameDVR_HonorUserFSEBehaviorMode = REG_DWORD 0x00000001 (1)`<br>`HKCU\System\GameConfigStore → GameDVR_FSEBehavior = REG_DWORD 0x00000002 (2)`<br>`HKCU\System\GameConfigStore → GameDVR_DXGIHonorFSEWindowsCompatible = REG_DWORD 0x00000001 (1)` |
| `gaming.windowed_optimizations` | **Оптимизация оконных игр**<br>Современная модель вывода для DirectX 10/11 игр в окне: ниже задержка, работает Auto HDR и VRR. | Безопасно | None | `HKCU\Software\Microsoft\DirectX\UserGpuPreferences → DirectXUserGlobalSettings = REG_SZ "SwapEffectUpgradeEnable=1;"` |
| `gaming.dynamic_tick_off` | **Отключить динамический тик**<br>Системный таймер тикает равномерно. Может снизить задержки, но слегка увеличивает энергопотребление. | Умеренно | Reboot | `bcdedit.exe /set disabledynamictick yes` |
| `gaming.global_timer_resolution` | **Глобальное разрешение таймера**<br>Возвращает старое поведение: запрос точного таймера одной программой действует на всю систему. | Умеренно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel → GlobalTimerResolutionRequests = REG_DWORD 0x00000001 (1)` |

## Питание

Схема питания, троттлинг, парковка ядер и энергосбережение устройств.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `power.ultimate_plan` | **Схема «Максимальная производительность»**<br>Создаёт и включает скрытую схему Ultimate Performance. На ноутбуках сильно сокращает время работы от батареи. | Умеренно | None | `power plan "FluffOS Ultimate" (ff1ff05e-b7e0-4a11-9e7a-0b17e5f1ff00)` |
| `power.throttling_off` | **Отключить Power Throttling**<br>Windows не замедляет фоновые процессы ради экономии энергии. | Умеренно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling → PowerThrottlingOff = REG_DWORD 0x00000001 (1)` |
| `power.usb_suspend_off` | **USB без засыпания**<br>Отключает выборочную приостановку USB: мышь, клавиатура и звуковые карты не «отваливаются». | Безопасно | None | `powercfg 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 → AC 0` |
| `power.pcie_aspm_off` | **PCIe без энергосбережения**<br>Отключает управление питанием канала PCI Express (от сети): меньше микрозадержек у GPU и NVMe. | Безопасно | None | `powercfg 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 → AC 0` |
| `power.cpu_min_100` | **Процессор всегда на 100%**<br>Минимальное состояние процессора 100% (от сети). Мгновенный отклик, но выше нагрев. | Умеренно | None | `powercfg 54533251-82be-4824-96c1-47b60b740d00 893dee8e-2bef-41e0-89c6-b55d0929964c → AC 100` |
| `power.core_parking_off` | **Отключить парковку ядер**<br>Все ядра всегда активны (от сети). Убирает задержку на «пробуждение» ядер. | Умеренно | None | `powercfg 54533251-82be-4824-96c1-47b60b740d00 0cc5b647-c1df-4637-891a-dec35c318583 → AC 100` |
| `power.disk_never_sleep` | **Диски не засыпают**<br>Отключает остановку дисков по таймеру (от сети). Нет пауз при обращении к HDD. | Безопасно | None | `powercfg 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e → AC 0` |

## Приватность

Телеметрия, реклама, Copilot, Recall и сбор данных.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `privacy.telemetry` | **Минимум телеметрии**<br>Политика диагностических данных на минимальном уровне, ограничен сбор логов. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection → AllowTelemetry = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection → LimitDiagnosticLogCollection = REG_DWORD 0x00000001 (1)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection → DisableOneSettingsDownloads = REG_DWORD 0x00000001 (1)` |
| `privacy.diagtrack_off` | **Отключить службы телеметрии**<br>Останавливает «Функциональные возможности для подключённых пользователей» (DiagTrack) и WAP Push. | Безопасно | None | `service DiagTrack → Disabled`<br>`service dmwappushservice → Disabled` |
| `privacy.advertising_id` | **Отключить рекламный ID**<br>Приложения не получают идентификатор для персонализированной рекламы. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo → Enabled = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo → DisabledByGroupPolicy = REG_DWORD 0x00000001 (1)` |
| `privacy.tailored_experiences` | **Без персональных «рекомендаций»**<br>Microsoft не использует диагностические данные для советов и рекламы. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy → TailoredExperiencesWithDiagnosticDataEnabled = REG_DWORD 0x00000000 (0)` |
| `privacy.activity_history` | **Отключить историю действий**<br>Windows не собирает и не отправляет историю запускаемых приложений и документов. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\System → EnableActivityFeed = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\System → PublishUserActivities = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\System → UploadUserActivities = REG_DWORD 0x00000000 (0)` |
| `privacy.web_search_off` | **Поиск без Bing**<br>Поиск в «Пуске» ищет только на ПК, без веб-результатов и подсказок Bing. | Безопасно | Explorer | `HKCU\Software\Policies\Microsoft\Windows\Explorer → DisableSearchBoxSuggestions = REG_DWORD 0x00000001 (1)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Search → BingSearchEnabled = REG_DWORD 0x00000000 (0)` |
| `privacy.copilot_off` | **Отключить Copilot**<br>Отключает Windows Copilot и убирает его кнопку. | Безопасно | Explorer | `HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot → TurnOffWindowsCopilot = REG_DWORD 0x00000001 (1)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot → TurnOffWindowsCopilot = REG_DWORD 0x00000001 (1)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → ShowCopilotButton = REG_DWORD 0x00000000 (0)` |
| `privacy.recall_off` | **Отключить Recall**<br>Запрещает Windows делать и анализировать снимки экрана (Windows 11 24H2). | Безопасно | None | `HKCU\Software\Policies\Microsoft\Windows\WindowsAI → DisableAIDataAnalysis = REG_DWORD 0x00000001 (1)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI → DisableAIDataAnalysis = REG_DWORD 0x00000001 (1)` |
| `privacy.feedback_off` | **Без запросов отзывов**<br>Windows перестаёт спрашивать мнение и показывать уведомления центра отзывов. | Безопасно | None | `HKCU\Software\Microsoft\Siuf\Rules → NumberOfSIUFInPeriod = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection → DoNotShowFeedbackNotifications = REG_DWORD 0x00000001 (1)` |
| `privacy.location_off` | **Отключить определение местоположения**<br>Запрещает доступ к геолокации для всей системы. Погода и карты не смогут определить город. | Умеренно | None | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location → Value = REG_SZ "Deny"` |
| `privacy.typing_data_off` | **Не собирать данные ввода**<br>Отключает отправку статистики набора текста и рукописного ввода. | Безопасно | None | `HKCU\Software\Microsoft\Input\TIPC → Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\InputPersonalization → RestrictImplicitInkCollection = REG_DWORD 0x00000001 (1)`<br>`HKCU\Software\Microsoft\InputPersonalization → RestrictImplicitTextCollection = REG_DWORD 0x00000001 (1)`<br>`HKCU\Software\Microsoft\InputPersonalization\TrainedDataStore → HarvestContacts = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Personalization\Settings → AcceptedPrivacyPolicy = REG_DWORD 0x00000000 (0)` |
| `privacy.telemetry_tasks` | **Отключить задачи телеметрии**<br>Отключает задания планировщика: Compatibility Appraiser, CEIP, сбор диагностики дисков и др. | Безопасно | None | `task \Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser → disabled`<br>`task \Microsoft\Windows\Application Experience\ProgramDataUpdater → disabled`<br>`task \Microsoft\Windows\Autochk\Proxy → disabled`<br>`task \Microsoft\Windows\Customer Experience Improvement Program\Consolidator → disabled`<br>`task \Microsoft\Windows\Customer Experience Improvement Program\UsbCeip → disabled`<br>`task \Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector → disabled`<br>`task \Microsoft\Windows\Feedback\Siuf\DmClient → disabled`<br>`task \Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload → disabled` |
| `privacy.error_reporting_off` | **Отключить отчёты об ошибках**<br>Отчёты о сбоях программ больше не формируются и не отправляются в Microsoft. | Безопасно | None | `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting → Disabled = REG_DWORD 0x00000001 (1)`<br>`service WerSvc → Disabled` |
| `privacy.app_launch_tracking_off` | **Не отслеживать запуск программ**<br>Windows не запоминает, что ты запускаешь. Список «Часто используемые» в «Пуске» пропадёт. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → Start_TrackProgs = REG_DWORD 0x00000000 (0)` |
| `privacy.suggestions_off` | **Без рекламы и автоустановки**<br>Отключает «советы», рекламу в «Пуске» и тихую установку продвигаемых приложений. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SilentInstalledAppsEnabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SystemPaneSuggestionsEnabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SoftLandingEnabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-310093Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-338388Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-338389Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-353694Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-353696Enabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → PreInstalledAppsEnabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → OemPreInstalledAppsEnabled = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent → DisableWindowsConsumerFeatures = REG_DWORD 0x00000001 (1)` |
| `privacy.cloud_clipboard_off` | **Отключить облачный буфер обмена**<br>Буфер обмена не синхронизируется между устройствами через облако. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\System → AllowCrossDeviceClipboard = REG_DWORD 0x00000000 (0)` |
| `privacy.dev_telemetry_off` | **Без телеметрии PowerShell и .NET**<br>Устанавливает переменные POWERSHELL_TELEMETRY_OPTOUT и DOTNET_CLI_TELEMETRY_OPTOUT. | Безопасно | None | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment → POWERSHELL_TELEMETRY_OPTOUT = REG_SZ "1"`<br>`HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment → DOTNET_CLI_TELEMETRY_OPTOUT = REG_SZ "1"` |
| `privacy.defender_samples_off` | **Defender не отправляет файлы**<br>Защитник не отправляет образцы подозрительных файлов в Microsoft. Облачная защита станет слабее. | Умеренно | None | `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Set-MpPreference -SubmitSamplesConsent 2"` |

## Сеть

Задержки, троттлинг сети, P2P-обновления и DNS.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `network.throttling_off` | **Без троттлинга сети**<br>Отключает ограничение сетевых пакетов при воспроизведении мультимедиа. | Безопасно | Reboot | `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile → NetworkThrottlingIndex = REG_DWORD 0xFFFFFFFF (4294967295)` |
| `network.nagle_off` | **Отключить алгоритм Нейгла**<br>Пакеты отправляются сразу, без склейки. Может снизить пинг в некоторых онлайн-играх. | Умеренно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\* → TcpAckFrequency = REG_DWORD 0x00000001 (1)`<br>`HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\* → TCPNoDelay = REG_DWORD 0x00000001 (1)` |
| `network.delivery_p2p_off` | **Обновления без P2P**<br>Windows не раздаёт и не качает обновления с других компьютеров. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization → DODownloadMode = REG_DWORD 0x00000000 (0)` |
| `network.ndu_off` | **Отключить монитор трафика (NDU)**<br>Отключает драйвер учёта трафика, известный утечками памяти. Статистика использования сети пропадёт. | Умеренно | Reboot | `service Ndu → Disabled` |
| `network.llmnr_off` | **Отключить LLMNR**<br>Отключает устаревший multicast-протокол имён: меньше широковещательного шума и рисков в публичных сетях. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient → EnableMulticast = REG_DWORD 0x00000000 (0)` |
| `network.auto_doh` | **Автоматический DNS over HTTPS**<br>Шифрует DNS-запросы, если твой DNS-сервер это поддерживает. | Безопасно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Services\Dnscache\Parameters → EnableAutoDoh = REG_DWORD 0x00000002 (2)` |

## Интерфейс

Проводник, панель задач, меню «Пуск» и внешний вид.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `interface.classic_context_menu` | **Классическое контекстное меню**<br>Полное меню правой кнопки сразу, без пункта «Показать дополнительные параметры». | Безопасно | Explorer | `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32 → (Default) = REG_SZ ""` |
| `interface.taskbar_left` | **Панель задач слева**<br>Кнопки панели задач и «Пуск» прижаты к левому краю, как в Windows 10. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → TaskbarAl = REG_DWORD 0x00000000 (0)` |
| `interface.file_extensions` | **Показывать расширения файлов**<br>Видно, что «фото.jpg.exe» — это программа. Полезно для безопасности. | Безопасно | Explorer | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → HideFileExt = REG_DWORD 0x00000000 (0)` |
| `interface.hidden_files` | **Показывать скрытые файлы**<br>Проводник показывает скрытые файлы и папки. | Безопасно | Explorer | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → Hidden = REG_DWORD 0x00000001 (1)` |
| `interface.widgets_off` | **Отключить виджеты**<br>Убирает панель новостей и погоды вместе с её фоновыми процессами. | Безопасно | Explorer | `HKLM\SOFTWARE\Policies\Microsoft\Dsh → AllowNewsAndInterests = REG_DWORD 0x00000000 (0)` |
| `interface.chat_icon_off` | **Убрать кнопку чата**<br>Скрывает кнопку Teams/чата на панели задач. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → TaskbarMn = REG_DWORD 0x00000000 (0)` |
| `interface.task_view_off` | **Убрать «Представление задач»**<br>Скрывает кнопку виртуальных рабочих столов (Win+Tab продолжит работать). | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → ShowTaskViewButton = REG_DWORD 0x00000000 (0)` |
| `interface.search_icon_only` | **Поиск — только значок**<br>Вместо широкой строки поиска на панели задач остаётся компактная иконка. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Search → SearchboxTaskbarMode = REG_DWORD 0x00000001 (1)` |
| `interface.start_recommendations_off` | **«Пуск» без рекомендаций**<br>Убирает советы, рекламу и уведомления аккаунта из меню «Пуск». | Безопасно | Explorer | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → Start_IrisRecommendations = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → Start_AccountNotifications = REG_DWORD 0x00000000 (0)` |
| `interface.open_this_pc` | **Проводник открывает «Этот компьютер»**<br>Проводник стартует с дисками, а не с «Главной». | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → LaunchTo = REG_DWORD 0x00000001 (1)` |
| `interface.dark_mode` | **Тёмная тема Windows**<br>Тёмное оформление для системы и приложений. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize → AppsUseLightTheme = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize → SystemUsesLightTheme = REG_DWORD 0x00000000 (0)` |
| `interface.transparency_off` | **Отключить прозрачность**<br>Убирает эффект акрила и прозрачности. Чуть меньше нагрузка на GPU. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize → EnableTransparency = REG_DWORD 0x00000000 (0)` |
| `interface.end_task` | **«Завершить задачу» на панели задач**<br>Добавляет пункт принудительного завершения программы в меню её значка на панели задач. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings → TaskbarEndTask = REG_DWORD 0x00000001 (1)` |
| `interface.verbose_status` | **Подробные сообщения при загрузке**<br>Показывает, что именно Windows делает при входе и выключении. | Безопасно | None | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System → VerboseStatus = REG_DWORD 0x00000001 (1)` |
| `interface.lockscreen_tips_off` | **Экран блокировки без советов**<br>Убирает «интересные факты» и рекламу с экрана блокировки. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → RotatingLockScreenOverlayEnabled = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager → SubscribedContent-338387Enabled = REG_DWORD 0x00000000 (0)` |
| `interface.clock_seconds` | **Секунды в часах**<br>Часы на панели задач показывают секунды. | Безопасно | Explorer | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → ShowSecondsInSystemClock = REG_DWORD 0x00000001 (1)` |
| `interface.compact_explorer` | **Компактный Проводник**<br>Уменьшает отступы между элементами в Проводнике. | Безопасно | Explorer | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced → UseCompactMode = REG_DWORD 0x00000001 (1)` |
| `interface.no_shortcut_suffix` | **Ярлыки без « — ярлык»**<br>Новые ярлыки создаются без приписки « — ярлык» в имени. | Безопасно | None | `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\NamingTemplates → ShortcutNameTemplate = REG_SZ "%s.lnk"` |

## Службы

Отключение служб, которые большинству не нужны.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `services.fax` | **Факс**<br>Служба факсов. Почти никому не нужна. | Безопасно | None | `service Fax → Disabled` |
| `services.retail_demo` | **Демо-режим магазина**<br>Служба витринного режима для магазинов электроники. | Безопасно | None | `service RetailDemo → Disabled` |
| `services.maps` | **Диспетчер скачанных карт**<br>Фоновое обновление офлайн-карт. | Безопасно | None | `service MapsBroker → Disabled` |
| `services.wallet` | **Кошелёк**<br>Служба Microsoft Wallet. | Безопасно | None | `service WalletService → Disabled` |
| `services.parental_controls` | **Родительский контроль**<br>Служба семейной безопасности. Не отключай, если она используется. | Безопасно | None | `service WpcMonSvc → Disabled` |
| `services.wmp_network` | **Сетевой доступ Windows Media Player**<br>Раздача медиатеки по сети. | Безопасно | None | `service WMPNetworkSvc → Disabled` |
| `services.diag_hub` | **Сборщик диагностики**<br>Служба Diagnostics Hub Standard Collector (нужна только разработчикам). | Безопасно | None | `service diagnosticshub.standardcollector.service → Disabled` |
| `services.print_spooler` | **Диспетчер печати**<br>Отключи, если у тебя нет принтера. Заодно закрывает уязвимости класса PrintNightmare. | Умеренно | None | `service Spooler → Disabled` |
| `services.xbox` | **Службы Xbox Live**<br>Авторизация, сохранения и сеть Xbox. Не отключай, если играешь через Game Pass/Xbox. | Умеренно | None | `service XblAuthManager → Disabled`<br>`service XblGameSave → Disabled`<br>`service XboxNetApiSvc → Disabled` |
| `services.phone` | **Телефонная служба**<br>Телефония и SMS через связанные устройства. | Умеренно | None | `service PhoneSvc → Disabled` |
| `services.geolocation` | **Служба геолокации**<br>Определение местоположения. Карты и погода не смогут найти тебя. | Умеренно | None | `service lfsvc → Disabled` |

## Приложения

Удаление предустановленных приложений. Вернуть можно только из Microsoft Store.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `apps.bing_news` | **Удалить «Новости»**<br>Приложение Microsoft News (Microsoft.BingNews). | Безопасно | None | `Remove-AppxPackage Microsoft.BingNews` |
| `apps.bing_weather` | **Удалить «Погоду»**<br>Приложение MSN Weather (Microsoft.BingWeather). | Безопасно | None | `Remove-AppxPackage Microsoft.BingWeather` |
| `apps.bing_search` | **Удалить Bing Search**<br>Компонент веб-поиска Bing (Microsoft.BingSearch). | Безопасно | None | `Remove-AppxPackage Microsoft.BingSearch` |
| `apps.get_help` | **Удалить «Техническую поддержку»**<br>Приложение Get Help (Microsoft.GetHelp). | Безопасно | None | `Remove-AppxPackage Microsoft.GetHelp` |
| `apps.tips` | **Удалить «Советы»**<br>Приложение Tips (Microsoft.Getstarted). | Безопасно | None | `Remove-AppxPackage Microsoft.Getstarted` |
| `apps.solitaire` | **Удалить Solitaire Collection**<br>Пасьянсы с рекламой (Microsoft.MicrosoftSolitaireCollection). | Безопасно | None | `Remove-AppxPackage Microsoft.MicrosoftSolitaireCollection` |
| `apps.feedback_hub` | **Удалить «Центр отзывов»**<br>Feedback Hub (Microsoft.WindowsFeedbackHub). | Безопасно | None | `Remove-AppxPackage Microsoft.WindowsFeedbackHub` |
| `apps.office_hub` | **Удалить «Microsoft 365 (Office)»**<br>Приложение-витрина Office (Microsoft.MicrosoftOfficeHub). Сам Office не затрагивается. | Безопасно | None | `Remove-AppxPackage Microsoft.MicrosoftOfficeHub` |
| `apps.clipchamp` | **Удалить Clipchamp**<br>Видеоредактор Clipchamp. | Безопасно | None | `Remove-AppxPackage Clipchamp.Clipchamp` |
| `apps.power_automate` | **Удалить Power Automate**<br>Power Automate Desktop. | Безопасно | None | `Remove-AppxPackage Microsoft.PowerAutomateDesktop` |
| `apps.cortana` | **Удалить Cortana**<br>Устаревший голосовой помощник. | Безопасно | None | `Remove-AppxPackage Microsoft.549981C3F5F10` |
| `apps.people` | **Удалить «Люди»**<br>Приложение контактов Microsoft.People. | Безопасно | None | `Remove-AppxPackage Microsoft.People` |
| `apps.todo` | **Удалить Microsoft To Do**<br>Списки задач Microsoft To Do. | Умеренно | None | `Remove-AppxPackage Microsoft.Todos` |
| `apps.maps` | **Удалить «Карты»**<br>Приложение Windows Maps. | Умеренно | None | `Remove-AppxPackage Microsoft.WindowsMaps` |
| `apps.movies` | **Удалить «Кино и ТВ»**<br>Видеоплеер Movies & TV (Microsoft.ZuneVideo). | Умеренно | None | `Remove-AppxPackage Microsoft.ZuneVideo` |
| `apps.teams` | **Удалить Teams**<br>Microsoft Teams (личный и рабочий клиент). | Умеренно | None | `Remove-AppxPackage MSTeams`<br>`Remove-AppxPackage MicrosoftTeams` |
| `apps.outlook_new` | **Удалить новый Outlook**<br>Приложение Outlook for Windows. | Умеренно | None | `Remove-AppxPackage Microsoft.OutlookForWindows` |
| `apps.phone_link` | **Удалить «Связь с телефоном»**<br>Phone Link (Microsoft.YourPhone). | Умеренно | None | `Remove-AppxPackage Microsoft.YourPhone` |
| `apps.quick_assist` | **Удалить «Быструю помощь»**<br>Quick Assist — удалённый доступ. Часто используется мошенниками. | Умеренно | None | `Remove-AppxPackage MicrosoftCorporationII.QuickAssist` |
| `apps.dev_home` | **Удалить Dev Home**<br>Панель для разработчиков Dev Home. | Безопасно | None | `Remove-AppxPackage Microsoft.Windows.DevHome` |
| `apps.family` | **Удалить Microsoft Family**<br>Приложение семейной безопасности. | Безопасно | None | `Remove-AppxPackage MicrosoftCorporationII.MicrosoftFamily` |
| `apps.copilot_app` | **Удалить приложение Copilot**<br>Отдельное приложение Microsoft Copilot. | Безопасно | None | `Remove-AppxPackage Microsoft.Copilot` |
| `apps.sound_recorder` | **Удалить «Звукозапись»**<br>Приложение Sound Recorder. | Умеренно | None | `Remove-AppxPackage Microsoft.WindowsSoundRecorder` |
| `apps.alarms` | **Удалить «Часы»**<br>Будильники, таймер и секундомер. | Умеренно | None | `Remove-AppxPackage Microsoft.WindowsAlarms` |
| `apps.sticky_notes` | **Удалить «Записки»**<br>Sticky Notes. Заметки в облаке не пропадут. | Умеренно | None | `Remove-AppxPackage Microsoft.MicrosoftStickyNotes` |
| `apps.xbox_apps` | **Удалить приложения Xbox**<br>Xbox App, Xbox TCUI и речевой оверлей. Game Pass перестанет работать. | Умеренно | None | `Remove-AppxPackage Microsoft.GamingApp`<br>`Remove-AppxPackage Microsoft.Xbox.TCUI`<br>`Remove-AppxPackage Microsoft.XboxSpeechToTextOverlay` |
| `apps.onedrive` | **Удалить OneDrive**<br>Удаляет клиент OneDrive. Файлы в облаке и локальная папка OneDrive останутся. | Умеренно | None | `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Stop-Process -Name OneDrive -Force -ErrorAction SilentlyContinue; $p = "$env:SystemRoot\System32\OneDriveSetup.exe"; if (-not (Test-Path $p)) { $p = "$env:SystemRoot\SysWOW64\OneDriveSetup.exe" }; Start-Process $p -ArgumentList '/uninstall' -Wait"` |

## Обновления

Контроль над Windows Update: перезагрузки, драйверы, отсрочка.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `updates.no_auto_restart` | **Без автоперезагрузок**<br>Windows не перезагружает ПК для обновлений, пока ты в системе. | Безопасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU → NoAutoRebootWithLoggedOnUsers = REG_DWORD 0x00000001 (1)` |
| `updates.no_driver_updates` | **Не обновлять драйверы через Windows Update**<br>Драйверы (особенно видеокарты) больше не подменяются автоматически. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate → ExcludeWUDriversInQualityUpdate = REG_DWORD 0x00000001 (1)` |
| `updates.defer_feature` | **Отложить крупные обновления на год**<br>Новые версии Windows (24H2, 25H2…) придут через 365 дней. Работает в Pro и выше. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate → DeferFeatureUpdates = REG_DWORD 0x00000001 (1)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate → DeferFeatureUpdatesPeriodInDays = REG_DWORD 0x0000016D (365)` |
| `updates.defer_quality` | **Отложить накопительные обновления на неделю**<br>Ежемесячные обновления приходят через 7 дней — успеют исправить проблемные. Pro и выше. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate → DeferQualityUpdates = REG_DWORD 0x00000001 (1)`<br>`HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate → DeferQualityUpdatesPeriodInDays = REG_DWORD 0x00000007 (7)` |
| `updates.store_auto_update_off` | **Без автообновления Store**<br>Приложения Microsoft Store обновляются только вручную. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\WindowsStore → AutoDownload = REG_DWORD 0x00000002 (2)` |
| `updates.no_mrt` | **Без средства удаления вредоносных программ**<br>Windows Update не скачивает ежемесячный MRT. | Умеренно | None | `HKLM\SOFTWARE\Policies\Microsoft\MRT → DontOfferThroughWUAU = REG_DWORD 0x00000001 (1)` |
| `updates.no_auto_update` | **Отключить автообновление**<br>Windows Update не проверяет и не ставит обновления сам. Без патчей безопасности система уязвима. | Опасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU → NoAutoUpdate = REG_DWORD 0x00000001 (1)` |
| `updates.services_off` | **Полностью отключить Windows Update**<br>Отключает службы обновления. Перестанут работать обновления и часть функций Microsoft Store. | Опасно | Reboot | `service wuauserv → Disabled`<br>`service UsoSvc → Disabled` |

## Опасная зона

Отключение защитных механизмов ради производительности. Только для опытных.

| ID | Твик | Risk | Restart | Changes |
|---|---|---|---|---|
| `security.vbs_off` | **Отключить VBS и целостность памяти**<br>Отключает виртуализационную защиту (HVCI). Даёт +5–15% FPS в некоторых играх, но ослабляет защиту ядра. | Опасно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard → EnableVirtualizationBasedSecurity = REG_DWORD 0x00000000 (0)`<br>`HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity → Enabled = REG_DWORD 0x00000000 (0)` |
| `security.mitigations_off` | **Отключить защиту от Spectre/Meltdown**<br>Убирает программные заплатки уязвимостей процессора. Чуть быстрее, но опасно. | Опасно | Reboot | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management → FeatureSettingsOverride = REG_DWORD 0x00000003 (3)`<br>`HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management → FeatureSettingsOverrideMask = REG_DWORD 0x00000003 (3)` |
| `security.defender_realtime_off` | **Отключить защиту Defender в реальном времени**<br>Требует выключенной «Защиты от подделки». Windows может включить защиту обратно. | Опасно | None | `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Set-MpPreference -DisableRealtimeMonitoring $true"` |
| `security.smartscreen_off` | **Отключить SmartScreen**<br>Windows перестаёт проверять скачанные файлы и сайты. | Опасно | None | `HKLM\SOFTWARE\Policies\Microsoft\Windows\System → EnableSmartScreen = REG_DWORD 0x00000000 (0)`<br>`HKCU\Software\Microsoft\Windows\CurrentVersion\AppHost → EnableWebContentEvaluation = REG_DWORD 0x00000000 (0)` |
| `security.uac_silent` | **UAC без запросов**<br>Программы получают права администратора без подтверждения. Очень опасно. | Опасно | None | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System → ConsentPromptBehaviorAdmin = REG_DWORD 0x00000000 (0)`<br>`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System → PromptOnSecureDesktop = REG_DWORD 0x00000000 (0)` |

