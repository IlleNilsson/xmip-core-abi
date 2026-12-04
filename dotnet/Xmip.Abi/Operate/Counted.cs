namespace Xmip.Abi.Operate;

/// <summary>
/// What a measurement counts. Never a bare number: a Stream at a Receive
/// Location, a Journey in a Work Process and a Message at a Send Location are
/// three different quantities, and Xmip keeps those words apart on every page.
/// ADR-0027 clause 5. The values are the header's <c>XMIP_COUNTED_*</c>.
/// From <see cref="Threads"/> to <see cref="RoomBytes"/> they are the
/// pressure on what a node bounds, each a level, in the order a surface says
/// them (ADR-0076 clause 1); what each means is the runtime's to say
/// (<c>xmip_counted_meaning_v1</c>).
/// </summary>
public enum Counted
{
    /// <summary>Streams, at a Receive Location.</summary>
    Streams = 1,

    /// <summary>Messages, at a Send Location.</summary>
    Messages = 2,

    /// <summary>Journeys, in a Work Process.</summary>
    Journeys = 3,

    /// <summary>Bytes, wherever content moved.</summary>
    Bytes = 4,

    /// <summary>Delivery or processing attempts awaiting another try.</summary>
    Retrying = 5,

    /// <summary>Delivery or processing outcomes that ended unsuccessfully.</summary>
    Failed = 6,

    /// <summary>Threads a pool runs now.</summary>
    Threads = 7,

    /// <summary>The most threads a pool may run.</summary>
    ThreadsMost = 8,

    /// <summary>Places held now.</summary>
    Places = 9,

    /// <summary>The most places of their kind held at once.</summary>
    PlacesMost = 10,

    /// <summary>Bytes a byte budget holds now.</summary>
    HeldBytes = 11,

    /// <summary>The most bytes a byte budget lets be held at once.</summary>
    HeldBytesMost = 12,

    /// <summary>Work waiting for room now.</summary>
    Waiting = 13,

    /// <summary>How long the work waiting longest has waited, in
    /// milliseconds.</summary>
    WaitedMs = 14,

    /// <summary>How long the last Message sent waited for the Ledger to be
    /// durable, in microseconds.</summary>
    SyncUs = 15,

    /// <summary>The room left where Xmip Storage keeps its files, in
    /// bytes.</summary>
    RoomBytes = 16,
}
