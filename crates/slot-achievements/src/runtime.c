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
