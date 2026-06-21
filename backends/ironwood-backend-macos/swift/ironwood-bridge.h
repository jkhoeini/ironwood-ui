#ifndef IRONWOOD_BRIDGE_H
#define IRONWOOD_BRIDGE_H

#include <stdint.h>
#include <stdbool.h>

typedef struct {
    float width;
    float height;
} IWSize;

typedef enum {
    IWPropValueTag_F64 = 0,
    IWPropValueTag_Bool = 1,
    IWPropValueTag_String = 2,
    IWPropValueTag_Color = 3,
    IWPropValueTag_Null = 4,
    IWPropValueTag_Bytes = 5,
} IWPropValueTag;

typedef struct {
    IWPropValueTag tag;
    double f64_val;
    bool bool_val;
    uint32_t color_val;
    const char *string_val;
    const uint8_t *bytes_ptr;
    uint64_t bytes_len;
} IWPropValue;

typedef void (*IWEventCallbackFn)(void *ctx, const char *event_json);

typedef struct {
    void *ctx;
    void (*create_view)(void *ctx, uint64_t id, const char *tag);
    void (*remove_view)(void *ctx, uint64_t id);
    void (*set_prop)(void *ctx, uint64_t id, const char *key, IWPropValue value);
    void (*set_frame)(void *ctx, uint64_t id, float x, float y, float w, float h);
    void (*insert_child)(void *ctx, uint64_t parent, uint64_t child, uint32_t index);
    void (*remove_child)(void *ctx, uint64_t parent, uint64_t child);
    void (*move_child)(void *ctx, uint64_t parent, uint64_t child, uint32_t new_index);
    void (*set_content_size)(void *ctx, uint64_t id, float w, float h);
    IWSize (*measure_text)(void *ctx, const char *text, const char *font_family,
                           float font_size, uint16_t font_weight, float max_width);
    void (*set_event_callback)(void *ctx, IWEventCallbackFn cb, void *cb_ctx);
    void (*make_first_responder)(void *ctx, uint64_t id);
    void (*set_window_prop)(void *ctx, const char *key, IWPropValue value);
    void (*run_loop)(void *ctx);
    void (*stop_loop)(void *ctx);
    void (*wake_main_thread)(void *ctx);
    void (*destroy)(void *ctx);
    void (*animate_prop)(void *ctx, uint64_t id, const char *key,
                         IWPropValue value, uint32_t duration_ms, const char *easing);
} IWBackendVTable;

#endif
