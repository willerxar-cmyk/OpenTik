#pragma once

#include "CoreMinimal.h"
#include "Subsystems/GameInstanceSubsystem.h"
#include "IWebSocket.h"
#include "OpenTikTypes.h"
#include "OpenTikLiveBridgeSubsystem.generated.h"

class FJsonObject;

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOpenTikEvent, const FOpenTikEvent&, Event);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOpenTikConnectionStatus, const FOpenTikConnectionStatus&, Status);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOpenTikServerConnection, bool, bConnected);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnOpenTikError, const FString&, Error);

/**
 * Subsystem de GameInstance que conecta ao WebSocket local do OpenTik.
 *
 * Uso em C++ (BeginPlay de um Actor/GameMode):
 *   if (UOpenTikLiveBridgeSubsystem* OpenTik = GetGameInstance()->GetSubsystem<UOpenTikLiveBridgeSubsystem>())
 *   {
 *       OpenTik->OnGift.AddDynamic(this, &AMyGameMode::HandleGift);
 *       OpenTik->Connect();
 *       OpenTik->ConnectChannel(TEXT("tiktok"), TEXT("@seucanal"), TEXT(""));
 *   }
 *
 * Em Blueprint: Get Game Instance -> Get Subsystem (OpenTik LiveBridge) e use os pinos
 * Connect / ConnectChannel / Bind Event to OnGift / OnAction / OnConnectionChanged.
 */
UCLASS()
class OPENTIKLIVEBRIDGE_API UOpenTikLiveBridgeSubsystem : public UGameInstanceSubsystem
{
    GENERATED_BODY()

public:
    UOpenTikLiveBridgeSubsystem();

    /** URL do WebSocket local do OpenTik. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "OpenTik")
    FString ServerUrl;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnEvent;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnGift;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnChat;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnLike;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnFollow;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnShare;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnSubscribe;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnJoin;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnViewerCount;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnAction;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikEvent OnSystem;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikConnectionStatus OnConnectionChanged;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikServerConnection OnServerConnectionChanged;

    UPROPERTY(BlueprintAssignable, Category = "OpenTik")
    FOnOpenTikError OnError;

    /** Abre o WebSocket local. Chame no BeginPlay (ou depois que o servidor Rust estiver rodando). */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void Connect();

    /** Fecha o WebSocket local. */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void Disconnect();

    /** Conecta o servidor a uma live. Provider: "tiktok" | "simulator" | "relay"; RoomId pode ser vazio. */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void ConnectChannel(const FString& Provider, const FString& Channel, const FString& RoomId);

    /** Encerra a sessão ativa (mantém o WebSocket local conectado). */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void DisconnectChannel();

    /** Envia um comando bruto: {"type": CommandType, "data": <DataJson>}. */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SendCommand(const FString& CommandType, const FString& DataJson);

    /** Envia um evento JSON diretamente ao simulador: {"type":"gift", ...}. */
    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SimulateEvent(const FString& EventJson);

    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SimulateGift(const FString& Username, const FString& GiftName, int32 Quantity, bool bComboCompleted);

    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SimulateChat(const FString& Username, const FString& Message);

    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SimulateLike(const FString& Username, int32 Count);

    UFUNCTION(BlueprintCallable, Category = "OpenTik")
    void SimulateFollow(const FString& Username);

    UFUNCTION(BlueprintPure, Category = "OpenTik")
    bool IsServerConnected() const;

    UFUNCTION(BlueprintPure, Category = "OpenTik")
    FOpenTikConnectionStatus GetConnectionStatus() const;

    virtual void Deinitialize() override;

private:
    void HandleConnected();
    void HandleConnectionError(const FString& Error);
    void HandleClosed(int32 StatusCode, const FString& Reason, bool bWasClean);
    void HandleMessage(const FString& Message);
    void ApplyStatusObject(const TSharedPtr<FJsonObject>& StatusObject);
    TSharedPtr<IWebSocket> Socket;
    FOpenTikConnectionStatus ConnectionStatus;
};
