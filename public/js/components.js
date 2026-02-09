// UI Components for StreamMax

/**
 * Create an event card element
 * @param {Object} event - Event data
 * @returns {HTMLElement} Event card element
 */
function createEventCard(event) {
    const card = document.createElement('div');
    card.className = 'event-card';
    card.onclick = () => {
        console.log('Event card clicked:', event.title);
        openEventModal(event);
    };

    // Determine if event is live
    const isLive = event.commence_time && new Date(event.commence_time) <= new Date();

    // Get sport info
    const sport = event.category?.sport || 'Other';
    const sportClass = getSportIconClass(sport);

    // Format time
    const timeStr = event.commence_time ? formatTime(new Date(event.commence_time)) : 'TBD';

    card.innerHTML = `
        <div class="event-card-header">
            ${isLive ? `
                <div class="event-badge live">
                    <span class="event-badge-dot"></span>
                    LIVE
                </div>
            ` : `
                <div class="event-badge upcoming">
                    ${timeStr}
                </div>
            `}
        </div>
        <div class="event-card-body">
            <div class="event-matchup">
                <div class="event-team">${event.home_team || 'TBD'}</div>
                <div class="event-vs">vs</div>
                <div class="event-team">${event.away_team || 'TBD'}</div>
            </div>
            <div class="event-meta">
                <div class="event-sport">
                    <span class="event-sport-icon ${sportClass}"></span>
                    <span>${sport}</span>
                </div>
            </div>
            ${event.category?.name ? `
                <div class="event-league">${event.category.name}</div>
            ` : ''}
        </div>
    `;

    return card;
}

/**
 * Get sport icon class name
 * @param {string} sport - Sport name
 * @returns {string} CSS class for icon
 */
function getSportIconClass(sport) {
    const sportLower = sport.toLowerCase();

    if (sportLower.includes('soccer') || sportLower.includes('football')) return 'icon-soccer';
    if (sportLower.includes('basketball') || sportLower.includes('nba')) return 'icon-basketball';
    if (sportLower.includes('american football') || sportLower.includes('nfl')) return 'icon-football';
    if (sportLower.includes('hockey') || sportLower.includes('nhl')) return 'icon-hockey';
    if (sportLower.includes('mma') || sportLower.includes('ufc') || sportLower.includes('boxing')) return 'icon-fight';
    if (sportLower.includes('tennis')) return 'icon-tennis';
    if (sportLower.includes('baseball')) return 'icon-baseball';
    if (sportLower.includes('formula') || sportLower.includes('racing')) return 'icon-racing';

    return 'icon-trophy';
}

/**
 * Format time for display
 * @param {Date} date - Date object
 * @returns {string} Formatted time string
 */
function formatTime(date) {
    const now = new Date();
    const diff = date - now;

    // If in the past, show "Live"
    if (diff < 0) return 'Live';

    // If less than 1 hour away
    if (diff < 3600000) {
        const minutes = Math.floor(diff / 60000);
        return `${minutes}m`;
    }

    // If today
    if (date.toDateString() === now.toDateString()) {
        return date.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' });
    }

    // Otherwise show date
    return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
}

/**
 * Create a stream option element
 * @param {Object} stream - Stream data
 * @param {number} index - Stream index
 * @returns {HTMLElement} Stream option element
 */
function createStreamOption(stream, index) {
    const option = document.createElement('div');
    option.className = 'stream-option';
    option.onclick = () => selectStream(stream, option);

    const qualityText = stream.quality || 'SD';
    const language = stream.language || 'English';
    const ads = stream.ads || 0;

    option.innerHTML = `
        <div class="stream-info">
            <div class="stream-name">${stream.streamer || stream.link_name || `Stream ${index + 1}`}</div>
            <div class="stream-details">
                <span class="stream-quality">${qualityText}</span>
                <span class="stream-language">${language}</span>
                ${ads > 0 ? `<span class="stream-ads warning">${ads} ads</span>` : '<span class="stream-ads success">No ads</span>'}
            </div>
            ${stream.note ? `<div style="font-size: 0.75rem; color: var(--text-muted); margin-top: 0.25rem;">${stream.note}</div>` : ''}
        </div>
        <button class="stream-action">Watch</button>
    `;

    return option;
}

/**
 * Select and play a stream
 * @param {Object} stream - Stream data
 * @param {HTMLElement} optionElement - Stream option element
 */
function selectStream(stream, optionElement) {
    // Remove active class from all options
    document.querySelectorAll('.stream-option').forEach(opt => {
        opt.classList.remove('active');
    });

    // Add active class to selected option
    optionElement.classList.add('active');

    // Get event title for player
    const title = document.getElementById('modalTitle').textContent;

    // Encode stream data for URL
    const streamData = {
        url: stream.url,
        stream_type: detectStreamType(stream.url),
        quality: stream.quality,
        streamer: stream.streamer,
        referer: stream.referer,
    };

    const encodedStream = btoa(JSON.stringify(streamData));
    const encodedTitle = encodeURIComponent(title);

    // Open in new window/tab
    const playerUrl = `/player.html?stream=${encodedStream}&title=${encodedTitle}`;
    window.open(playerUrl, '_blank', 'width=1280,height=720');
}

/**
 * Detect stream type from URL
 * @param {string} url - Stream URL
 * @returns {string} Stream type
 */
function detectStreamType(url) {
    if (url.includes('.m3u8')) return 'hls';
    if (url.includes('.mp4')) return 'mp4';
    if (url.includes('.webm')) return 'webm';
    return 'unknown';
}

/**
 * Open event detail modal
 * @param {Object} event - Event data
 */
function openEventModal(event) {
    const modal = document.getElementById('eventModal');
    const title = document.getElementById('modalTitle');
    const meta = document.getElementById('modalMeta');
    const streamsList = document.getElementById('streamsList');

    // Set title
    title.textContent = event.title;

    // Set meta info
    const sport = event.category?.sport || 'Sports';
    const league = event.category?.name || '';
    const isLive = event.commence_time && new Date(event.commence_time) <= new Date();

    const sportClass = getSportIconClass(sport);

    meta.innerHTML = `
        <span class="meta-item"><span class="event-sport-icon ${sportClass} small"></span> ${sport}</span>
        ${league ? `<span class="meta-item">• ${league}</span>` : ''}
        ${isLive ? '<span class="meta-item live">• LIVE</span>' : ''}
    `;

    // Reset player placeholder
    const placeholder = document.querySelector('.player-placeholder');
    placeholder.style.display = 'flex';
    placeholder.innerHTML = '<div class="loader"></div><p>Loading streams...</p>';

    // Populate streams with loading state
    streamsList.innerHTML = `
        <div class="loading-state" style="padding: 2rem; text-align: center;">
            <div class="spinner" style="width: 30px; height: 30px; border-width: 3px;"></div>
            <p style="color: var(--text-muted); font-size: 0.875rem; margin-top: 1rem;">Finding best streams...</p>
        </div>
    `;

    // Fetch live streams
    if (typeof API !== 'undefined' && API.fetchEvent) {
        API.fetchEvent(event.id)
            .then(updatedEvent => {
                if (updatedEvent && updatedEvent.streams) {
                    renderStreamsList(updatedEvent.streams, streamsList);
                } else {
                    renderStreamsList([], streamsList);
                }
            })
            .catch(err => {
                console.error("Failed to fetch streams:", err);
                streamsList.innerHTML = `
                    <p style="color: var(--danger); text-align: center; padding: 1rem;">
                        Failed to load streams. <br>
                        <button onclick="openEventModal(${JSON.stringify(event).replace(/"/g, '&quot;')})" 
                                style="margin-top:0.5rem; padding: 0.25rem 0.5rem; cursor: pointer;">
                            Retry
                        </button>
                    </p>
                `;
            });
    } else {
        // Fallback if API not available
        renderStreamsList(event.streams, streamsList);
    }

    // Show modal
    modal.classList.add('active');
    document.body.style.overflow = 'hidden';
}

function renderStreamsList(streams, container) {
    container.innerHTML = '';
    if (streams && streams.length > 0) {
        streams.forEach((stream, index) => {
            container.appendChild(createStreamOption(stream, index));
        });
    } else {
        container.innerHTML = `
            <div class="empty-streams" style="text-align: center; padding: 2rem;">
                <p style="color: var(--text-muted);">No streams found at the moment.</p>
                <p style="font-size: 0.75rem; color: var(--text-muted); margin-top: 0.5rem;">Try again closer to start time.</p>
            </div>`;
    }
}

/**
 * Close event detail modal
 */
function closeModal() {
    const modal = document.getElementById('eventModal');
    modal.classList.remove('active');
    document.body.style.overflow = '';
}

// Export functions
window.createEventCard = createEventCard;
window.createStreamOption = createStreamOption;
window.openEventModal = openEventModal;
window.closeModal = closeModal;
window.getSportIconClass = getSportIconClass;
window.detectStreamType = detectStreamType;
