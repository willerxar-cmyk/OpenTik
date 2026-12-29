#pragma once

#include "CoreMinimal.h"
#include "OpenTikTypes.generated.h"

/** Evento normalizado do OpenTik (presente, chat, curtida, seguidor, ação de regra...). */
USTRUCT(BlueprintType)
struct OPENTIKLIVEBRIDGE_API FOpenTikEvent
{
    GENERATED_BODY()

    FOpenTikEvent();

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Id;

    /** gift, chat, like, follow, share, subscribe, join, viewer_count, action ou system. */
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Type;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Source;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int64 Timestamp;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Username;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString DisplayName;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString UserId;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Avatar;

    // Presente
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    int64 GiftId;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    FString GiftName;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    int64 Diamonds;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    int64 Quantity;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    int64 RepeatCount;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    bool bComboCompleted;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Gift")
    FString GroupId;

    // Chat
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Chat")
    FString Message;

    // Curtidas
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Likes")
    int64 Count;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Likes")
    int64 TotalLikes;

    // Plateia / inscrição
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int64 Viewers;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int64 TotalViewers;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int64 SubMonth;

    // Ações disparadas por regras
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    FString Action;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    FString Target;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    int64 Amount;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    FString Text;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    FString RuleId;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik|Action")
    FString RuleName;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Detail;
};

/** Estado da conexão do servidor OpenTik com a live. */
USTRUCT(BlueprintType)
struct OPENTIKLIVEBRIDGE_API FOpenTikConnectionStatus
{
    GENERATED_BODY()

    FOpenTikConnectionStatus();

    /** disconnected, connecting, connected, reconnecting ou error. */
    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString State;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Provider;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Channel;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString RoomId;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int64 Since;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    FString Error;

    UPROPERTY(BlueprintReadOnly, Category = "OpenTik")
    int32 Reconnects;
};
