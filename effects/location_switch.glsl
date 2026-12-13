#version 100
precision mediump float;

varying vec2 uv;
varying vec4 color;

uniform float u_time;
uniform float u_strength;
uniform float u_flash;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

// Палитра с плавным сдвигом оттенка.
vec3 palette(float h) {
    return 0.5 + 0.5 * cos(6.28318 * (h + vec3(0.0, 0.33, 0.67)));
}

void main() {
    float t = u_time;

    // --- СРЫВ СТРОК ---
    // Строки "плывут" в стороны, как при потере сигнала.
    float band = floor(uv.y * 52.0);
    float band_time = floor(t * 22.0);
    float band_rnd = hash(vec2(band, band_time));
    float band_shift = (band_rnd - 0.5) * 0.06;
    vec2 p = uv + vec2(band_shift, 0.0);

    // --- ЦВЕТНОЙ ШУМ ---
    // Каналы шумят независимо друг от друга, поэтому помехи
    // переливаются цветом, а не выглядят серой рябью.
    float frame = floor(t * 50.0);
    float channel_shift = 0.004 + band_rnd * 0.008;
    float r = hash(
        floor((p + vec2(channel_shift, 0.0)) * vec2(300.0, 169.0))
        + vec2(frame * 13.0, frame * 7.0)
    );
    float g = hash(
        floor(p * vec2(340.0, 191.0))
        + vec2(frame * 29.0, frame * 11.0) + 17.0
    );
    float b = hash(
        floor((p - vec2(channel_shift, 0.0)) * vec2(280.0, 157.0))
        + vec2(frame * 17.0, frame * 31.0) + 41.0
    );
    vec3 col = vec3(r, g, b);

    // Общая яркость, чтобы цветной шум не превратился в кашу.
    float grain = hash(floor(p * vec2(256.0, 144.0)) + vec2(frame * 13.0, frame * 7.0));
    float fine = hash(floor(p * vec2(768.0, 432.0)) + vec2(frame * 31.0, frame * 19.0));
    grain = mix(grain, fine, 0.3);

    col *= 0.55 + 0.95 * grain;
    col = pow(col, vec3(1.2)) * 1.25;

    // --- ЦВЕТОВОЙ СДВИГ ---
    // Оттенок медленно плывёт по кадру и зависит от строки,
    // из-за чего помехи идут цветными волнами.
    vec3 tint = palette(fract(t * 0.18 + uv.y * 0.35 + band_rnd * 0.12));
    col = mix(col, col * tint * 1.9, 0.6);

    // Редкие яркие искры случайного цвета.
    float spark_rnd = hash(floor(p * vec2(512.0, 288.0)) + frame);
    float spark = step(0.993, spark_rnd);
    vec3 spark_color = mix(vec3(1.0), palette(fract(spark_rnd * 7.0 + t * 0.3)), 0.65);
    col = mix(col, spark_color, spark * 0.85);

    // Сканлайны.
    float scan = 0.8 + 0.2 * step(0.5, fract(uv.y * 240.0));
    col *= scan;

    // Цветные полосы срыва строк.
    float tear_row = floor(uv.y * 72.0);
    float tear_time = floor(t * 18.0);
    float tear_rnd = hash(vec2(tear_row, tear_time));
    float tear = step(0.94, tear_rnd);
    vec3 tear_color = palette(fract(tear_rnd * 3.0 + t * 0.25));
    col = mix(col, tear_color * 0.8, tear * 0.75);

    // Бегущая цветная полоса синхронизации.
    float roll = fract(uv.y - t * 0.45);
    float hum = 1.0 - smoothstep(0.0, 0.09, abs(roll - 0.5));
    vec3 roll_color = palette(fract(t * 0.3 + 0.5));
    col += roll_color * hum * 0.25;

    // Общее мерцание.
    col *= 0.92 + 0.08 * sin(t * 63.0);

    // Вспышка в момент переключения.
    col = mix(col, vec3(1.0), u_flash);

    // Виньетка по краям.
    vec2 d = uv - 0.5;
    col *= 1.0 - dot(d, d) * 0.35;

    // На краях переключения помехи "растворяются" пятнами, а в пике
    // полностью закрывают кадр, чтобы смена локации была незаметной.
    float alpha = clamp(u_strength * 1.25 + (grain - 0.5) * 0.35 - 0.12, 0.0, 1.0);
    alpha = max(alpha, u_flash);

    gl_FragColor = vec4(clamp(col, 0.0, 1.0), alpha) * color;
}
