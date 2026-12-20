/* Small C ABI around the unmodified rcheevos runtime. Only the RA worker calls it. */
#include "rc_runtime.h"
#include <stdint.h>
#include <stddef.h>

typedef struct {
    size_t start, len;
} slot_region;

typedef struct {
    const uint8_t *ram;
    const slot_region *regions;
    size_t region_count;
    uint32_t *earned;
    size_t capacity, count;
    int invalid;
    /* slotPlus (GKD): for an N64 game, the 64 KB blocks copied into ram (NULL: all of it),
       and the blocks this frame read. */
    const uint64_t *present;
    uint64_t *read;
} slot_frame;

#define SLOT_BLOCK_SHIFT 16
#define SLOT_BLOCKS 128

/* The runtime's event/validation callbacks have no userdata argument. */
static _Thread_local slot_frame *current;

static int valid_address(uint32_t address) {
    size_t i;
    for (i = 0; i < current->region_count; ++i) {
        const slot_region *region = &current->regions[i];
        if (address >= region->start && address - region->start < region->len)
            return 1;
    }
    return 0;
}

static uint32_t peek(uint32_t address, uint32_t bytes, void *unused) {
    uint32_t value = 0, i;
    (void)unused;
    for (i = 0; i < bytes; ++i) {
        if (address > UINT32_MAX - i || !valid_address(address + i)) {
            current->invalid = 1;
            return 0;
        }
        {
            uint32_t block = (address + i) >> SLOT_BLOCK_SHIFT;
            if (block < SLOT_BLOCKS) {
                if (current->read)
                    current->read[block >> 6] |= (uint64_t)1 << (block & 63);
                /* A block not copied this frame holds an older frame's bytes: void the frame,
                   as an invalid read does; it is copied from the next frame on. */
                if (current->present && !((current->present[block >> 6] >> (block & 63)) & 1)) {
                    current->invalid = 1;
                    return 0;
                }
            }
        }
        value |= ((uint32_t)current->ram[address + i]) << (8 * i);
    }
    return value;
}

static void event(const rc_runtime_event_t *ev) {
    if (ev->type == RC_RUNTIME_EVENT_ACHIEVEMENT_TRIGGERED && current->count < current->capacity)
        current->earned[current->count++] = ev->id;
}

size_t slot_ra_frame(rc_runtime_t *runtime, const uint8_t *ram,
                     const slot_region *regions, size_t region_count,
                     uint32_t *earned, size_t capacity, char *presence, size_t presence_size,
                     const uint64_t *present, uint64_t *read) {
    slot_frame frame = { ram, regions, region_count, earned, capacity, 0, 0, present, read };
    current = &frame;
    rc_runtime_validate_addresses(runtime, event, valid_address);
    rc_runtime_do_frame(runtime, event, peek, NULL, NULL);
    rc_runtime_get_richpresence(runtime, presence, presence_size, peek, NULL, NULL);
    presence[presence_size - 1] = 0;
    current = NULL;
    /* An invalid indirect read cannot count as an observed zero or satisfy a trigger. */
    if (frame.invalid) { presence[0] = 0; rc_runtime_reset(runtime); return 0; }
    return frame.count;
}

/* slotPlus 3.4: a frame checked on the emulator's own thread, reading the core's memory where
 * it lies rather than a copy, for a console whose memory is too big to copy every frame (the
 * DS's 4 MB). Each span is a stretch of RetroAchievements' address space and where the core
 * keeps it. */
typedef struct {
    size_t start, len;
    const uint8_t *ptr;
} slot_live_span;

typedef struct {
    const slot_live_span *spans;
    size_t count;
    int invalid;
} slot_live;

static uint32_t live_peek(uint32_t address, uint32_t bytes, void *ud) {
    slot_live *live = (slot_live *)ud;
    uint32_t value = 0, i;
    size_t s;
    for (s = 0; s < live->count; ++s) {
        const slot_live_span *span = &live->spans[s];
        if (address >= span->start && (size_t)address - span->start + bytes <= span->len) {
            const uint8_t *at = span->ptr + ((size_t)address - span->start);
            for (i = 0; i < bytes; ++i)
                value |= ((uint32_t)at[i]) << (8 * i);
            return value;
        }
    }
    live->invalid = 1;
    return 0;
}

static _Thread_local slot_live *live_current;

static int live_valid_address(uint32_t address) {
    size_t s;
    for (s = 0; s < live_current->count; ++s) {
        const slot_live_span *span = &live_current->spans[s];
        if (address >= span->start && (size_t)address - span->start < span->len)
            return 1;
    }
    return 0;
}

size_t slot_ra_frame_live(rc_runtime_t *runtime, const slot_live_span *spans, size_t span_count,
                          uint32_t *earned, size_t capacity, char *presence, size_t presence_size,
                          int want_presence) {
    slot_frame frame = { NULL, NULL, 0, earned, capacity, 0, 0 };
    slot_live live = { spans, span_count, 0 };
    current = &frame;
    live_current = &live;
    rc_runtime_validate_addresses(runtime, event, live_valid_address);
    rc_runtime_do_frame(runtime, event, live_peek, &live, NULL);
    if (want_presence) {
        rc_runtime_get_richpresence(runtime, presence, presence_size, live_peek, &live, NULL);
        presence[presence_size - 1] = 0;
    }
    current = NULL;
    live_current = NULL;
    if (live.invalid) { if (want_presence) presence[0] = 0; rc_runtime_reset(runtime); return 0; }
    return frame.count;
}
