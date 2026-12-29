#include "OpenTikLiveBridgeSubsystem.h"
#include "OpenTikLiveBridgeModule.h"
#include "WebSocketsModule.h"
#include "Dom/JsonObject.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"

namespace
{
    FString EscapeJson(const FString& Value)
    {
        FString Out;
        Out.Reserve(Value.Len() + 8);
        for (const TCHAR Ch : Value)
        {
            switch (Ch)
            {
            case '"': Out += TEXT("\\\""); break;
            case '\\': Out += TEXT("\\\\"); break;
            case '\n': Out += TEXT("\\n"); break;
            case '\r': Out += TEXT("\\r"); break;
            case '\t': Out += TEXT("\\t"); break;
            default: Out.AppendChar(Ch); break;
            }
        }
        return Out;
    }

    FString GetStr(const TSharedPtr<FJsonObject>& Obj, const TCHAR* Field)
    {
        FString Value;
        if (Obj.IsValid())
        {
            Obj->TryGetStringField(Field, Value);
        }
        return Value;
    }

    int64 GetInt(const TSharedPtr<FJsonObject>& Obj, const TCHAR* Field)
    {
        double Value = 0.0;
        if (Obj.IsValid() && Obj->TryGetNumberField(Field, Value))
        {
            return static_cast<int64>(Value);
        }
        return 0;
    }

    bool GetBool(const TSharedPtr<FJsonObject>& Obj, const TCHAR* Field, bool bDefault = false)
    {
        bool bValue = bDefault;
        if (Obj.IsValid())
        {
            Obj->TryGetBoolField(Field, bValue);
        }
        return bValue;
    }

    TSharedPtr<FJsonObject> GetObject(const TSharedPtr<FJsonObject>& Obj, const TCHAR* Field)
    {
        const TSharedPtr<FJsonObject>* Found = nullptr;
        if (Obj.IsValid() && Obj->TryGetObjectField(Field, Found) && Found != nullptr)
        {
            return *Found;
        }
        return nullptr;
    }
}

UOpenTikLiveBridgeSubsystem::UOpenTikLiveBridgeSubsystem()
    : ServerUrl(TEXT("ws://127.0.0.1:21213/ws"))
{
}

void UOpenTikLiveBridgeSubsystem::Deinitialize()
{
    Disconnect();
    Super::Deinitialize();
}

void UOpenTikLiveBridgeSubsystem::Connect()
{
    Disconnect();

    Socket = FWebSocketsModule::Get().CreateWebSocket(ServerUrl, TEXT(""));
    Socket->OnConnected().AddUObject(this, &UOpenTikLiveBridgeSubsystem::HandleConnected);
    Socket->OnConnectionError().AddUObject(this, &UOpenTikLiveBridgeSubsystem::HandleConnectionError);
    Socket->OnClosed().AddUObject(this, &UOpenTikLiveBridgeSubsystem::HandleClosed);
    Socket->OnMessage().AddUObject(this, &UOpenTikLiveBridgeSubsystem::HandleMessage);
    Socket->Connect();

    UE_LOG(LogOpenTik, Log, TEXT("Conectando ao WebSocket local %s"), *ServerUrl);
}

void UOpenTikLiveBridgeSubsystem::Disconnect()
{
    if (!Socket.IsValid())
    {
        return;
    }

    Socket->OnConnected().RemoveAll(this);
    Socket->OnConnectionError().RemoveAll(this);
    Socket->OnClosed().RemoveAll(this);
    Socket->OnMessage().RemoveAll(this);
    Socket->Close();
    Socket.Reset();
    OnServerConnectionChanged.Broadcast(false);
}

bool UOpenTikLiveBridgeSubsystem::IsServerConnected() const
{
    return Socket.IsValid() && Socket->IsConnected();
}

FOpenTikConnectionStatus UOpenTikLiveBridgeSubsystem::GetConnectionStatus() const
{
    return ConnectionStatus;
}

void UOpenTikLiveBridgeSubsystem::HandleConnected()
{
    UE_LOG(LogOpenTik, Log, TEXT("WebSocket local conectado."));
    OnServerConnectionChanged.Broadcast(true);
}

void UOpenTikLiveBridgeSubsystem::HandleConnectionError(const FString& Error)
{
    UE_LOG(LogOpenTik, Warning, TEXT("Erro no WebSocket local: %s"), *Error);
    OnError.Broadcast(Error);
    OnServerConnectionChanged.Broadcast(false);
}

void UOpenTikLiveBridgeSubsystem::HandleClosed(int32 StatusCode, const FString& Reason, bool bWasClean)
{
    UE_LOG(LogOpenTik, Log, TEXT("WebSocket local fechado (%d, %s, clean=%d)"), StatusCode, *Reason, bWasClean ? 1 : 0);
    Socket.Reset();
    OnServerConnectionChanged.Broadcast(false);
}

void UOpenTikLiveBridgeSubsystem::SendCommand(const FString& CommandType, const FString& DataJson)
{
    if (!IsServerConnected())
    {
        const FString Message = TEXT("WebSocket local não conectado. Rode o servidor OpenTik e chame Connect().");
        UE_LOG(LogOpenTik, Warning, TEXT("%s"), *Message);
        OnError.Broadcast(Message);
        return;
    }

    const FString Payload = FString::Printf(TEXT("{\"type\":\"%s\",\"data\":%s}"), *EscapeJson(CommandType), DataJson.IsEmpty() ? TEXT("{}") : *DataJson);
    Socket->Send(Payload);
}

void UOpenTikLiveBridgeSubsystem::ConnectChannel(const FString& Provider, const FString& Channel, const FString& RoomId)
{
    FString Data = FString::Printf(TEXT("{\"provider\":\"%s\",\"channel\":\"%s\""), *EscapeJson(Provider), *EscapeJson(Channel));
    if (!RoomId.IsEmpty())
    {
        Data += FString::Printf(TEXT(",\"room_id\":\"%s\""), *EscapeJson(RoomId));
    }
    Data += TEXT("}");
    SendCommand(TEXT("connect"), Data);
}

void UOpenTikLiveBridgeSubsystem::DisconnectChannel()
{
    SendCommand(TEXT("disconnect"), TEXT("{}"));
}

void UOpenTikLiveBridgeSubsystem::SimulateEvent(const FString& EventJson)
{
    SendCommand(TEXT("simulate"), EventJson);
}

void UOpenTikLiveBridgeSubsystem::SimulateGift(const FString& Username, const FString& GiftName, int32 Quantity, bool bComboCompleted)
{
    const FString Data = FString::Printf(
        TEXT("{\"type\":\"gift\",\"username\":\"%s\",\"gift_name\":\"%s\",\"quantity\":%d,\"combo_completed\":%s}"),
        *EscapeJson(Username), *EscapeJson(GiftName), FMath::Max(Quantity, 1), bComboCompleted ? TEXT("true") : TEXT("false"));
    SendCommand(TEXT("simulate"), Data);
}

void UOpenTikLiveBridgeSubsystem::SimulateChat(const FString& Username, const FString& Message)
{
    const FString Data = FString::Printf(
        TEXT("{\"type\":\"chat\",\"username\":\"%s\",\"message\":\"%s\"}"),
        *EscapeJson(Username), *EscapeJson(Message));
    SendCommand(TEXT("simulate"), Data);
}

void UOpenTikLiveBridgeSubsystem::SimulateLike(const FString& Username, int32 Count)
{
    const FString Data = FString::Printf(
        TEXT("{\"type\":\"like\",\"username\":\"%s\",\"count\":%d}"),
        *EscapeJson(Username), FMath::Max(Count, 1));
    SendCommand(TEXT("simulate"), Data);
}

void UOpenTikLiveBridgeSubsystem::SimulateFollow(const FString& Username)
{
    const FString Data = FString::Printf(
        TEXT("{\"type\":\"follow\",\"username\":\"%s\"}"),
        *EscapeJson(Username));
    SendCommand(TEXT("simulate"), Data);
}

void UOpenTikLiveBridgeSubsystem::HandleMessage(const FString& Message)
{
    TSharedPtr<FJsonObject> Root;
    const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Message);
    if (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid())
    {
        return;
    }

    const FString Kind = GetStr(Root, TEXT("type"));
    const TSharedPtr<FJsonObject> Data = GetObject(Root, TEXT("data"));
    if (!Data.IsValid())
    {
        return;
    }

    if (Kind == TEXT("event"))
    {
        FOpenTikEvent Ev;
        Ev.Id = GetStr(Data, TEXT("id"));
        Ev.Type = GetStr(Data, TEXT("type"));
        Ev.Source = GetStr(Data, TEXT("source"));
        Ev.Timestamp = GetInt(Data, TEXT("timestamp"));
        Ev.Username = GetStr(Data, TEXT("username"));
        Ev.DisplayName = GetStr(Data, TEXT("display_name"));
        Ev.UserId = GetStr(Data, TEXT("user_id"));
        Ev.Avatar = GetStr(Data, TEXT("avatar"));
        Ev.GiftId = GetInt(Data, TEXT("gift_id"));
        Ev.GiftName = GetStr(Data, TEXT("gift_name"));
        Ev.Diamonds = GetInt(Data, TEXT("diamonds"));
        Ev.Quantity = GetInt(Data, TEXT("quantity"));
        Ev.RepeatCount = GetInt(Data, TEXT("repeat_count"));
        Ev.bComboCompleted = GetBool(Data, TEXT("combo_completed"), false);
        Ev.GroupId = GetStr(Data, TEXT("group_id"));
        Ev.Message = GetStr(Data, TEXT("message"));
        Ev.Count = GetInt(Data, TEXT("count"));
        Ev.TotalLikes = GetInt(Data, TEXT("total_likes"));
        Ev.Viewers = GetInt(Data, TEXT("viewers"));
        Ev.TotalViewers = GetInt(Data, TEXT("total_viewers"));
        Ev.SubMonth = GetInt(Data, TEXT("sub_month"));
        Ev.Action = GetStr(Data, TEXT("action"));
        Ev.Target = GetStr(Data, TEXT("target"));
        Ev.Amount = GetInt(Data, TEXT("amount"));
        Ev.Text = GetStr(Data, TEXT("text"));
        Ev.RuleId = GetStr(Data, TEXT("rule_id"));
        Ev.RuleName = GetStr(Data, TEXT("rule_name"));
        Ev.Detail = GetStr(Data, TEXT("detail"));

        OnEvent.Broadcast(Ev);
        if (Ev.Type == TEXT("gift")) OnGift.Broadcast(Ev);
        else if (Ev.Type == TEXT("chat")) OnChat.Broadcast(Ev);
        else if (Ev.Type == TEXT("like")) OnLike.Broadcast(Ev);
        else if (Ev.Type == TEXT("follow")) OnFollow.Broadcast(Ev);
        else if (Ev.Type == TEXT("share")) OnShare.Broadcast(Ev);
        else if (Ev.Type == TEXT("subscribe")) OnSubscribe.Broadcast(Ev);
        else if (Ev.Type == TEXT("join")) OnJoin.Broadcast(Ev);
        else if (Ev.Type == TEXT("viewer_count")) OnViewerCount.Broadcast(Ev);
        else if (Ev.Type == TEXT("action")) OnAction.Broadcast(Ev);
        else if (Ev.Type == TEXT("system")) OnSystem.Broadcast(Ev);
    }
    else if (Kind == TEXT("status"))
    {
        ApplyStatusObject(Data);
    }
    else if (Kind == TEXT("hello"))
    {
        ApplyStatusObject(GetObject(Data, TEXT("status")));
    }
    else if (Kind == TEXT("ack"))
    {
        if (!GetBool(Data, TEXT("ok"), true))
        {
            const FString Error = FString::Printf(TEXT("%s: %s"), *GetStr(Data, TEXT("command")), *GetStr(Data, TEXT("error")));
            UE_LOG(LogOpenTik, Warning, TEXT("%s"), *Error);
            OnError.Broadcast(Error);
        }
    }
}

void UOpenTikLiveBridgeSubsystem::ApplyStatusObject(const TSharedPtr<FJsonObject>& StatusObject)
{
    const TSharedPtr<FJsonObject> Conn = GetObject(StatusObject, TEXT("connection"));
    if (!Conn.IsValid())
    {
        return;
    }

    ConnectionStatus.State = GetStr(Conn, TEXT("state"));
    ConnectionStatus.Provider = GetStr(Conn, TEXT("provider"));
    ConnectionStatus.Channel = GetStr(Conn, TEXT("channel"));
    ConnectionStatus.RoomId = GetStr(Conn, TEXT("room_id"));
    ConnectionStatus.Since = GetInt(Conn, TEXT("since"));
    ConnectionStatus.Error = GetStr(Conn, TEXT("error"));
    ConnectionStatus.Reconnects = static_cast<int32>(GetInt(Conn, TEXT("reconnects")));

    OnConnectionChanged.Broadcast(ConnectionStatus);
}
