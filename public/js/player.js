// Player.js - Video player with HLS support

let hls = null;
let video = null;
let streamData = null;
let hideControlsTimeout = null;

// Initialize player on page load
document.addEventListener('DOMContentLoaded', () => {
    video = document.getElementById('videoPlayer');

    // Get stream data from URL parameters
    const params = new URLSearchParams(window.location.search);
    const streamParam = params.get('stream');
    const title = params.get('title') || 'Live Stream';

    document.getElementById('playerTitle').textContent = title;

    if (streamParam) {
        try {
            streamData = JSON.parse(atob(streamParam));
            loadStream(streamData);
        } catch (e) {
            console.error('Failed to parse stream data:', e);
            showError('Invalid stream data');
        }
    } else {
        showError('No stream data provided');
    }

    // Set up video event listeners
    setupVideoListeners();

    // Set up mouse movement for showing/hiding controls
    setupControlsAutoHide();
});

function setupVideoListeners() {
    video.addEventListener('loadedmetadata', () => {
        console.log('Video metadata loaded');
        document.getElementById('loadingState').style.display = 'none';
        video.style.display = 'block';
        document.getElementById('controls').style.display = 'flex';
    });

    video.addEventListener('play', () => {
        document.getElementById('playBtn').textContent = '⏸';
    });

    video.addEventListener('pause', () => {
        document.getElementById('playBtn').textContent = '▶';
    });

    video.addEventListener('timeupdate', updateProgress);

    video.addEventListener('error', (e) => {
        console.error('Video error:', e);
        showError('Failed to play video. The stream may be offline or incompatible.');
    });
}

function setupControlsAutoHide() {
    const container = document.querySelector('.player-container');
    const header = document.getElementById('playerHeader');
    const controls = document.getElementById('controls');

    container.addEventListener('mousemove', () => {
        header.classList.remove('hidden');
        controls.classList.remove('hidden');

        clearTimeout(hideControlsTimeout);
        hideControlsTimeout = setTimeout(() => {
            if (!video.paused) {
                header.classList.add('hidden');
                controls.classList.add('hidden');
            }
        }, 3000);
    });

    container.addEventListener('mouseleave', () => {
        if (!video.paused) {
            header.classList.add('hidden');
            controls.classList.add('hidden');
        }
    });
}

async function loadStream(data) {
    console.log('Loading stream:', data);

    const streamUrl = data.url || data.video_url;
    const streamType = data.stream_type || detectStreamType(streamUrl);

    if (streamType === 'hls' || streamUrl.includes('.m3u8')) {
        loadHLSStream(streamUrl);
    } else {
        loadDirectStream(streamUrl);
    }

    // Load quality variants if available
    if (data.variants && data.variants.length > 1) {
        loadQualityOptions(data.variants);
    }
}

function loadHLSStream(url) {
    if (Hls.isSupported()) {
        hls = new Hls({
            enableWorker: true,
            lowLatencyMode: true,
            backBufferLength: 90,
        });

        hls.loadSource(url);
        hls.attachMedia(video);

        hls.on(Hls.Events.MANIFEST_PARSED, () => {
            console.log('HLS manifest parsed');
            video.play().catch(e => {
                console.log('Autoplay prevented:', e);
            });
        });

        hls.on(Hls.Events.ERROR, (event, data) => {
            console.error('HLS error:', data);
            if (data.fatal) {
                switch (data.type) {
                    case Hls.ErrorTypes.NETWORK_ERROR:
                        console.log('Network error, trying to recover...');
                        hls.startLoad();
                        break;
                    case Hls.ErrorTypes.MEDIA_ERROR:
                        console.log('Media error, trying to recover...');
                        hls.recoverMediaError();
                        break;
                    default:
                        showError('Fatal error loading stream');
                        break;
                }
            }
        });
    } else if (video.canPlayType('application/vnd.apple.mpegurl')) {
        // Native HLS support (Safari)
        video.src = url;
        video.addEventListener('loadedmetadata', () => {
            video.play().catch(e => {
                console.log('Autoplay prevented:', e);
            });
        });
    } else {
        showError('HLS not supported in this browser');
    }
}

function loadDirectStream(url) {
    video.src = url;
    video.addEventListener('loadedmetadata', () => {
        video.play().catch(e => {
            console.log('Autoplay prevented:', e);
        });
    });
}

function detectStreamType(url) {
    if (url.includes('.m3u8')) return 'hls';
    if (url.includes('.mp4')) return 'mp4';
    if (url.includes('.webm')) return 'webm';
    return 'unknown';
}

function loadQualityOptions(variants) {
    const selector = document.getElementById('qualitySelector');
    selector.innerHTML = '';

    variants.forEach((variant, index) => {
        const option = document.createElement('button');
        option.className = 'quality-option';
        option.textContent = variant.quality;
        option.onclick = () => switchQuality(variant.url, option);

        if (index === 0) {
            option.classList.add('active');
        }

        selector.appendChild(option);
    });
}

function switchQuality(url, optionElement) {
    const currentTime = video.currentTime;
    const wasPlaying = !video.paused;

    // Update active state
    document.querySelectorAll('.quality-option').forEach(opt => {
        opt.classList.remove('active');
    });
    optionElement.classList.add('active');

    // Switch stream
    if (hls) {
        hls.loadSource(url);
    } else {
        video.src = url;
    }

    // Resume playback
    video.currentTime = currentTime;
    if (wasPlaying) {
        video.play();
    }

    toggleQuality(); // Hide selector
}

function togglePlay() {
    if (video.paused) {
        video.play();
    } else {
        video.pause();
    }
}

function toggleMute() {
    video.muted = !video.muted;
    document.querySelector('.volume-btn').textContent = video.muted ? '🔇' : '🔊';
}

function toggleFullscreen() {
    if (!document.fullscreenElement) {
        document.querySelector('.player-container').requestFullscreen();
    } else {
        document.exitFullscreen();
    }
}

function toggleQuality() {
    const selector = document.getElementById('qualitySelector');
    selector.classList.toggle('active');
}

function seek(event) {
    const bar = document.getElementById('progressBar');
    const rect = bar.getBoundingClientRect();
    const percent = (event.clientX - rect.left) / rect.width;
    video.currentTime = percent * video.duration;
}

function updateProgress() {
    const percent = (video.currentTime / video.duration) * 100;
    document.getElementById('progressFilled').style.width = percent + '%';

    const current = formatTime(video.currentTime);
    const total = formatTime(video.duration);
    document.getElementById('timeDisplay').textContent = `${current} / ${total}`;
}

function formatTime(seconds) {
    if (isNaN(seconds)) return '0:00';

    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return `${mins}:${secs.toString().padStart(2, '0')}`;
}

function showError(message) {
    document.getElementById('loadingState').style.display = 'none';
    document.getElementById('errorState').style.display = 'block';
    document.getElementById('errorMessage').textContent = message;
}

function retryStream() {
    document.getElementById('errorState').style.display = 'none';
    document.getElementById('loadingState').style.display = 'block';

    if (streamData) {
        loadStream(streamData);
    } else {
        location.reload();
    }
}

function closePlayer() {
    // Clean up
    if (hls) {
        hls.destroy();
    }

    // Go back or close window
    if (window.history.length > 1) {
        window.history.back();
    } else {
        window.close();
    }
}

// Keyboard shortcuts
document.addEventListener('keydown', (e) => {
    switch (e.key) {
        case ' ':
            e.preventDefault();
            togglePlay();
            break;
        case 'f':
            toggleFullscreen();
            break;
        case 'm':
            toggleMute();
            break;
        case 'ArrowLeft':
            video.currentTime -= 10;
            break;
        case 'ArrowRight':
            video.currentTime += 10;
            break;
    }
});
