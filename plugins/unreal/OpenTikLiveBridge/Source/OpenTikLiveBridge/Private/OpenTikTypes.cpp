#include "OpenTikTypes.h"

FOpenTikEvent::FOpenTikEvent()
    : Timestamp(0)
    , GiftId(0)
    , Diamonds(0)
    , Quantity(0)
    , RepeatCount(0)
    , bComboCompleted(false)
    , Count(0)
    , TotalLikes(0)
    , Viewers(0)
    , TotalViewers(0)
    , SubMonth(0)
    , Amount(0)
{
}

FOpenTikConnectionStatus::FOpenTikConnectionStatus()
    : State(TEXT("disconnected"))
    , Since(0)
    , Reconnects(0)
{
}
