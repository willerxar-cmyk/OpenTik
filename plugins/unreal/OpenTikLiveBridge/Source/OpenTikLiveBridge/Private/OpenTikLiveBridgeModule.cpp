#include "OpenTikLiveBridgeModule.h"

DEFINE_LOG_CATEGORY(LogOpenTik);

void FOpenTikLiveBridgeModule::StartupModule()
{
    UE_LOG(LogOpenTik, Log, TEXT("OpenTik LiveBridge carregado."));
}

void FOpenTikLiveBridgeModule::ShutdownModule()
{
}

IMPLEMENT_MODULE(FOpenTikLiveBridgeModule, OpenTikLiveBridge)
